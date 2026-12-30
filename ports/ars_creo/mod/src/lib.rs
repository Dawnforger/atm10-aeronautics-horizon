//! Horizon port of Ars Creo (`ars_creo`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon host glue, block/block-entity parts, and commands live here.

pub mod rules;
mod game;
mod optional_data;

use game::{from_direction, lock, nbt_bool, nbt_double, nbt_float, read_facing_level, tell};
use mod_api::*;
use rules::{
    add_pos, compute_wheel_status, format_source_display, format_turret_display,
    gold_block_offset, is_gold_block_id, mb_to_potion_ceil, placement_facing, potion_to_mb,
    source_jar_fill_state, Facing, WheelConfig, WheelStatus, SOURCE_JAR_MAX,
    SOURCE_JAR_MAX_FILL_STATE, STARBUNCLE_WHEEL_ID,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// NBT keys persisted on the Starbuncle Wheel block entity.
const NBT_FACING: &str = "facing";
const NBT_GOLD_BONUS: &str = "gold_bonus";
const NBT_SPEED: &str = "speed";
const NBT_STRESS_CAPACITY: &str = "stress_capacity";

/// Registered server commands for inspecting Ars Creo mechanics and conversions.
const COMMANDS: [&str; 6] = [
    "ars_creo info",
    "ars_creo wheel <pos:block_pos>",
    "ars_creo convert potion_to_mb <amount:integer>",
    "ars_creo convert mb_to_potion <mb:integer>",
    "ars_creo source <amount:integer>",
    "ars_creo display turret <spell:text>",
];

/// Shared mod state across hooks and Parts.
#[derive(Default)]
pub struct State {
    config: WheelConfig,
    /// True when both `ars_nouveau` and `create` are present (gates cross-mod recipe).
    deps_loaded: AtomicBool,
    /// Last known kinetic status for loaded Starbuncle Wheels, keyed by `(dimension, pos)`.
    wheels: Mutex<HashMap<(String, [i32; 3]), WheelStatus>>,
}

#[derive(Default)]
pub struct ArsCreo {
    s: Arc<State>,
}

/// Combined block & block-entity behavior for `ars_creo:starbuncle_wheel`.
struct WheelPart(Arc<State>);

fn eval_wheel_at_server(
    host: &dyn ServerHost,
    pos: [i32; 3],
    cfg: &WheelConfig,
) -> Option<WheelStatus> {
    let dim = host.dimension();
    let level = host.level(dim)?;
    let state = level.block_state(host, pos)?;
    let block_name = state.block().id(host);
    if block_name != STARBUNCLE_WHEEL_ID {
        return None;
    }
    let facing = level
        .block_property(host, pos, "facing")
        .as_deref()
        .and_then(Facing::parse)
        .unwrap_or(Facing::North);
    let has_gold = gold_block_offset(facing)
        .and_then(|d| level.block_state(host, add_pos(pos, d)))
        .is_some_and(|st| is_gold_block_id(&st.block().id(host)));
    Some(compute_wheel_status(facing, has_gold, cfg))
}

fn format_wheel_status(pos: [i32; 3], status: &WheelStatus) -> String {
    let bonus = if status.has_gold_block {
        "gold block boost active"
    } else {
        "base speed (place gold block clockwise to boost)"
    };
    format!(
        "Starbuncle Wheel [{}, {}, {}] facing={} speed={} RPM (signed {}) capacity={} SU [{}]",
        pos[0],
        pos[1],
        pos[2],
        status.facing.as_str(),
        status.rpm_magnitude,
        status.signed_rpm,
        status.stress_capacity,
        bonus
    )
}

#[mod_api::horizon_part]
impl BlockPart for WheelPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        // Match StarbuncleWheelBlock.getStateForPlacement:
        // copy facing from clicked Starbuncle Wheel, otherwise player's horizontal facing
        // (opposite when sneaking).
        let pos = [event.context.pos.x, event.context.pos.y, event.context.pos.z];
        let behind_dir = from_direction(event.context.face).opposite();
        let behind_pos = add_pos(pos, behind_dir.offset());
        let adj_wheel_facing = level
            .block_state(behind_pos)
            .filter(|st| level.state_block(*st) == Some(STARBUNCLE_WHEEL_ID))
            .map(|st| read_facing_level(level, st));
        let player_horiz = Facing::from_yaw(event.context.yaw);
        let chosen = placement_facing(adj_wheel_facing, player_horiz, event.context.sneaking);
        level
            .state_with_property(event.state, "facing", chosen.as_str())
            .map(Some)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let status = eval_wheel_at_server(&*host, pos, &self.0.config)?;
        let dim = host.dimension().to_string();
        lock(&self.0.wheels).insert((dim, pos), status);
        tell(host, event.click.player, format_wheel_status(pos, &status));
        Some(InteractionResult::Success)
    }
}

fn initial_wheel_nbt(cfg: &WheelConfig) -> Compound {
    let mut nbt = Compound::new();
    let initial = compute_wheel_status(Facing::North, false, cfg);
    nbt.insert(NBT_FACING.into(), Tag::String(initial.facing.as_str().into()));
    nbt.insert(NBT_GOLD_BONUS.into(), Tag::Byte(0));
    nbt.insert(
        NBT_SPEED.into(),
        Tag::Float(initial.signed_rpm.to_bits()),
    );
    nbt.insert(
        NBT_STRESS_CAPACITY.into(),
        Tag::Double(initial.stress_capacity.to_bits()),
    );
    nbt
}

#[mod_api::horizon_part]
impl BlockEntityPart for WheelPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        let _ = event.block;
        Some(initial_wheel_nbt(&self.0.config))
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == STARBUNCLE_WHEEL_ID {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(status) = eval_wheel_at_server(&*host, event.pos, &self.0.config) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let dim = host.dimension().to_string();
        lock(&self.0.wheels).insert((dim, event.pos), status);

        let nbt = &event.entity.nbt;
        let prev_bonus = nbt_bool(nbt, NBT_GOLD_BONUS).unwrap_or(false);
        let prev_speed = nbt_float(nbt, NBT_SPEED);
        let prev_capacity = nbt_double(nbt, NBT_STRESS_CAPACITY);
        let new_facing = status.facing.as_str();
        let prev_facing = match nbt.get(&NBT_FACING.into()) {
            Some(Tag::String(s)) => s.to_string_lossy(),
            _ => String::new(),
        };
        let changed = prev_bonus != status.has_gold_block
            || prev_facing != new_facing
            || prev_speed != Some(status.signed_rpm)
            || prev_capacity != Some(status.stress_capacity);

        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let nbt_mut = &mut event.entity.nbt;
        nbt_mut.insert(NBT_FACING.into(), Tag::String(new_facing.into()));
        nbt_mut.insert(
            NBT_GOLD_BONUS.into(),
            Tag::Byte(if status.has_gold_block { 1 } else { 0 }),
        );
        nbt_mut.insert(
            NBT_SPEED.into(),
            Tag::Float(status.signed_rpm.to_bits()),
        );
        nbt_mut.insert(
            NBT_STRESS_CAPACITY.into(),
            Tag::Double(status.stress_capacity.to_bits()),
        );
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// Dispatch one of [`COMMANDS`]. Returns `None` if the command is not owned by `ars_creo`.
fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    command: &CommandInvocation,
) -> Option<Text> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"ars_creo") {
        return None;
    }
    let line = match words.as_slice() {
        ["ars_creo", "info"] => {
            let tracked = lock(&s.wheels).len();
            format!(
                "Ars Creo: wheel base={} RPM, gold bonus={} RPM, stress={} SU/RPM, potion=2.5mB/unit, source_jar=10000 (tracked wheels: {})",
                s.config.base_speed,
                s.config.bonus_speed,
                s.config.stress_capacity,
                tracked
            )
        }
        ["ars_creo", "wheel"] => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some(Text::literal("ars_creo wheel: missing block position"));
            };
            match eval_wheel_at_server(&*host, *pos, &s.config) {
                Some(status) => format_wheel_status(*pos, &status),
                None => format!(
                    "No Starbuncle Wheel at [{}, {}, {}]",
                    pos[0], pos[1], pos[2]
                ),
            }
        }
        ["ars_creo", "convert", "potion_to_mb"] => {
            let Some(CommandArgumentValue::Integer(amount)) = command.argument("amount") else {
                return Some(Text::literal("ars_creo convert potion_to_mb: missing amount"));
            };
            let mb = potion_to_mb(*amount);
            format!("{amount} potion units = {mb} mB")
        }
        ["ars_creo", "convert", "mb_to_potion"] => {
            let Some(CommandArgumentValue::Integer(mb)) = command.argument("mb") else {
                return Some(Text::literal("ars_creo convert mb_to_potion: missing mB"));
            };
            let units = mb_to_potion_ceil(*mb);
            format!("{mb} mB = {units} potion units")
        }
        ["ars_creo", "source"] => {
            let Some(CommandArgumentValue::Integer(amount)) = command.argument("amount") else {
                return Some(Text::literal("ars_creo source: missing source amount"));
            };
            let clamped = (*amount).clamp(0, SOURCE_JAR_MAX);
            let fill = source_jar_fill_state(clamped);
            let label = format_source_display(2, false, clamped).join(" | ");
            format!("{label} (fill={fill}/{SOURCE_JAR_MAX_FILL_STATE}, max={SOURCE_JAR_MAX})")
        }
        ["ars_creo", "display", "turret"] => {
            let spell = match command.argument("spell") {
                Some(CommandArgumentValue::String(s)) => Some(s.as_str().to_owned()),
                Some(CommandArgumentValue::Id(s)) => Some(s.to_string()),
                _ => None,
            };
            let lines = format_turret_display(2, false, spell.as_deref());
            lines.join(" | ")
        }
        _ => return None,
    };
    Some(Text::literal(line))
}

#[mod_api::horizon_mod]
impl Hooks for ArsCreo {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        let s = self.s.clone();
        let deps_ok =
            ctx.mods().get("ars_nouveau").is_some() && ctx.mods().get("create").is_some();
        s.deps_loaded.store(deps_ok, Ordering::Relaxed);
        let wheel_be = r
            .block_entity_type("starbuncle_wheel")
            .blocks(&[STARBUNCLE_WHEEL_ID])
            .build();
        let _ = r.block_entity_part(&wheel_be, WheelPart(s));
    }

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        // Gate the cross-mod recipe so standalone Horizon logs zero invalid ingredients.
        if self.s.deps_loaded.load(Ordering::Relaxed) {
            event.files.push((
                optional_data::STARBUNCLE_WHEEL_RECIPE_KEY.to_owned(),
                optional_data::STARBUNCLE_WHEEL_RECIPE.to_vec(),
            ));
        }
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
        match run_command(&self.s, host, event.command) {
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

    #[test]
    fn registers_wheel_parts_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("ars_creo", Box::new(ArsCreo::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(STARBUNCLE_WHEEL_ID));
            assert_eq!(COMMANDS.len(), 6);
        });
    }

    #[test]
    fn all_commands_use_typed_placeholders() {
        for usage in COMMANDS {
            let mut rest = usage;
            while let Some(start) = rest.find('<') {
                let after = &rest[start + 1..];
                let end = after.find('>').expect("unclosed placeholder");
                let token = &after[..end];
                assert!(
                    token.contains(':'),
                    "placeholder <{token}> in `{usage}` must be <name:kind>"
                );
                if token.ends_with(":text") {
                    assert!(
                        after[end + 1..].trim().is_empty(),
                        "<x:text> must be last in `{usage}`"
                    );
                }
                rest = &after[end + 1..];
            }
        }
    }

    #[test]
    fn data_pack_files_gated_on_deps_presence() {
        let mod_inst = ArsCreo::default();
        let mut host = FakeHost::new();

        // Standalone (missing ars_nouveau / create): emit 0 files.
        mod_inst.s.deps_loaded.store(false, Ordering::Relaxed);
        let mut files = Vec::new();
        mod_inst.data_pack_files(&mut host, &mut DataPackFilesEvent { files: &mut files });
        assert!(files.is_empty());

        // With both dependencies loaded: emit authentic normalized shapeless recipe.
        mod_inst.s.deps_loaded.store(true, Ordering::Relaxed);
        mod_inst.data_pack_files(&mut host, &mut DataPackFilesEvent { files: &mut files });
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, "recipe/ars_creo:starbuncle_wheel");
        let text = std::str::from_utf8(&files[0].1).expect("utf-8 recipe");
        assert!(text.contains("\"minecraft:crafting_shapeless\""), "got: {text}");
        assert!(text.contains("\"ars_nouveau:starbuncle_charm\""), "got: {text}");
        assert!(text.contains("\"create:water_wheel\""), "got: {text}");
        assert!(text.contains("\"ars_creo:starbuncle_wheel\""), "got: {text}");
        assert!(!text.contains("\"item\":"), "expected flat string ingredients: {text}");
    }

    #[test]
    fn commands_report_real_ars_creo_values() {
        let mod_inst = ArsCreo::default();
        let mut host = FakeHost::new();

        let info_cmd = make_cmd(&["ars_creo", "info"], vec![]);
        let msg = run_command(&mod_inst.s, &mut host, &info_cmd).expect("handled");
        let s = format!("{msg:?}");
        assert!(s.contains("base=16 RPM"), "got: {s}");
        assert!(s.contains("gold bonus=24 RPM"), "got: {s}");
        assert!(s.contains("16 SU/RPM"), "got: {s}");

        let p2mb = make_cmd(
            &["ars_creo", "convert", "potion_to_mb"],
            vec![("amount", CommandArgumentValue::Integer(100))],
        );
        let msg = run_command(&mod_inst.s, &mut host, &p2mb).expect("handled");
        assert!(format!("{msg:?}").contains("250 mB"));

        let mb2p = make_cmd(
            &["ars_creo", "convert", "mb_to_potion"],
            vec![("mb", CommandArgumentValue::Integer(251))],
        );
        let msg = run_command(&mod_inst.s, &mut host, &mb2p).expect("handled");
        assert!(format!("{msg:?}").contains("101 potion units"));

        let src = make_cmd(
            &["ars_creo", "source"],
            vec![("amount", CommandArgumentValue::Integer(5500))],
        );
        let msg = run_command(&mod_inst.s, &mut host, &src).expect("handled");
        let s = format!("{msg:?}");
        assert!(s.contains("Source: 5500 (fill=6/11, max=10000)"), "got: {s}");

        let src_clamp = make_cmd(
            &["ars_creo", "source"],
            vec![("amount", CommandArgumentValue::Integer(99_999))],
        );
        let msg = run_command(&mod_inst.s, &mut host, &src_clamp).expect("handled");
        let s = format!("{msg:?}");
        assert!(s.contains("Source: 10000 (fill=11/11, max=10000)"), "got: {s}");

        let turret = make_cmd(
            &["ars_creo", "display", "turret"],
            vec![("spell", CommandArgumentValue::String("Break".to_owned()))],
        );
        let msg = run_command(&mod_inst.s, &mut host, &turret).expect("handled");
        let s = format!("{msg:?}");
        assert!(s.contains("Spell: Break"), "got: {s}");

        let turret_empty = make_cmd(
            &["ars_creo", "display", "turret"],
            vec![("spell", CommandArgumentValue::String(String::new()))],
        );
        let msg = run_command(&mod_inst.s, &mut host, &turret_empty).expect("handled");
        let s = format!("{msg:?}");
        assert!(s.contains("No Spell set."), "got: {s}");
    }

    #[test]
    fn wheel_command_handles_missing_pos() {
        let mod_inst = ArsCreo::default();
        let mut host = FakeHost::new();

        let missing = make_cmd(&["ars_creo", "wheel"], vec![]);
        let msg = run_command(&mod_inst.s, &mut host, &missing).expect("handled");
        assert!(format!("{msg:?}").contains("missing block position"));
    }

    #[test]
    fn block_entity_initial_nbt_keys_match_schema() {
        let nbt = initial_wheel_nbt(&WheelConfig::default());
        assert_eq!(nbt_bool(&nbt, NBT_GOLD_BONUS), Some(false));
        assert_eq!(nbt_float(&nbt, NBT_SPEED), Some(-16.0));
        assert_eq!(nbt_double(&nbt, NBT_STRESS_CAPACITY), Some(256.0));
        match nbt.get(&NBT_FACING.into()) {
            Some(Tag::String(s)) => assert_eq!(s.to_string_lossy(), "north"),
            other => panic!("unexpected facing tag: {other:?}"),
        }
    }

    #[test]
    fn foreign_command_returns_none() {
        let mod_inst = ArsCreo::default();
        let mut host = FakeHost::new();
        let foreign = make_cmd(&["say"], vec![]);
        assert!(run_command(&mod_inst.s, &mut host, &foreign).is_none());
    }

    #[test]
    fn block_entity_ticks_only_for_starbuncle_wheel() {
        let state = Arc::new(State::default());
        let part = WheelPart(state);
        let host = FakeHost::new();
        let mut ev = BlockEntityTicksEvent {
            block: STARBUNCLE_WHEEL_ID,
            ticks: false,
        };
        part.block_entity_ticks(&host, &mut ev);
        assert!(ev.ticks);

        let mut other = BlockEntityTicksEvent {
            block: "minecraft:stone",
            ticks: false,
        };
        part.block_entity_ticks(&host, &mut other);
        assert!(!other.ticks);
    }

    #[test]
    fn wheel_status_format_includes_speed_and_boost() {
        let cfg = WheelConfig::default();
        let base = compute_wheel_status(Facing::North, false, &cfg);
        let text = format_wheel_status([1, 64, 2], &base);
        assert!(text.contains("speed=16 RPM"));
        assert!(text.contains("capacity=256 SU"));
        assert!(text.contains("base speed"));

        let boosted = compute_wheel_status(Facing::East, true, &cfg);
        let text = format_wheel_status([1, 64, 2], &boosted);
        assert!(text.contains("speed=24 RPM"));
        assert!(text.contains("capacity=384 SU"));
        assert!(text.contains("gold block boost active"));
    }
}
