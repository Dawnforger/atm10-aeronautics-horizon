//! Horizon port of Item Collectors (`itemcollectors`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon host glue lives in `game.rs`, clean-room UI in `ui.rs`, and hook/part
//! wiring lives here.

pub mod rules;
mod game;
mod ui;

use game::PreviewCache;
use mod_api::*;
use rules::{
    CollectorAction, CollectorConfig, CollectorKind, FilterEntry, ADVANCED_COLLECTOR,
    BASIC_COLLECTOR, FILTER_SLOTS,
};
use std::sync::Arc;

/// Commands registered under `/itemcollectors`.
const COMMANDS: &[&str] = &[
    "itemcollectors info <x:integer> <y:integer> <z:integer>",
    "itemcollectors range <x:integer> <y:integer> <z:integer> <rx:integer> <ry:integer> <rz:integer>",
    "itemcollectors whitelist <x:integer> <y:integer> <z:integer> <enabled:word>",
    "itemcollectors durability <x:integer> <y:integer> <z:integer> <enabled:word>",
    "itemcollectors showarea <x:integer> <y:integer> <z:integer> <enabled:word>",
    "itemcollectors filter <x:integer> <y:integer> <z:integer> <slot:integer> <item:id>",
    "itemcollectors clearfilter <x:integer> <y:integer> <z:integer> <slot:integer>",
];

/// Shared mod state across hooks and Parts.
#[derive(Default)]
pub struct State {
    config: CollectorConfig,
    previews: PreviewCache,
}

/// Top-level Horizon mod handle.
#[derive(Default)]
pub struct Itemcollectors {
    state: Arc<State>,
}

/// Container declaration for the basic collector (config menu only; zero item slots).
pub fn basic_container() -> ModContainer {
    ModContainer {
        slots: 0,
        faces: std::array::from_fn(|_| Vec::new()),
        inputs: Vec::new(),
        outputs: Vec::new(),
        menu: Some(ui::BASIC_MENU_ID.to_string()),
    }
}

/// Container declaration for the advanced collector (9 internal filter slots; not hopper-accessible).
pub fn advanced_container() -> ModContainer {
    ModContainer {
        slots: FILTER_SLOTS,
        faces: std::array::from_fn(|_| Vec::new()),
        inputs: Vec::new(),
        outputs: Vec::new(),
        menu: Some(ui::ADVANCED_MENU_ID.to_string()),
    }
}

/// Block and block-entity behavior shared by basic and advanced collectors.
pub struct CollectorPart {
    kind: CollectorKind,
    state: Arc<State>,
}

#[mod_api::horizon_part]
impl BlockPart for CollectorPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = game::facing_from_clicked(event.context.face);
        level
            .state_with_property(event.state, rules::FACING_PROPERTY, facing.as_str())
            .map(Some)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CollectorPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let pos = event.pos;
        let facing = game::facing_at(&*host, level, pos);
        let cfg = self.state.config;
        let state = game::read_state(&*host, &event.entity.nbt, &event.entity.items, self.kind, cfg);
        game::sync_data_slots(&mut event.entity, &state, cfg);
        let _ = game::collect_tick(host, level, pos, facing, &state, cfg);
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        Some(game::build_update_tag(&event.entity.nbt, self.kind, self.state.config))
    }

    fn block_entity_data_received(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityDataReceivedEvent<'_>,
    ) {
        let Some(pos) = event.entity.position(&*host) else {
            return;
        };
        self.state.previews.update(host.dimension(), pos, event.tag);
    }

    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(match self.kind {
            CollectorKind::Basic => ui::basic_screen(),
            CollectorKind::Advanced => ui::advanced_screen(),
        })
    }

    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        ui::draw_screen(self.kind, event.data, &mut *event.draw, event.origin);
    }

    fn screen_click(&self, _host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        ui::click_button(self.kind, event.at)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(action) = CollectorAction::from_button_id(event.context.id) else {
            return;
        };
        let cfg = self.state.config;
        let pos = event.context.pos;
        let mut st = game::read_state(&*host, &event.entity.nbt, &event.entity.items, self.kind, cfg);
        if st.apply_action(action, cfg) {
            game::write_state(&mut event.entity.nbt, &st);
            game::sync_data_slots(&mut event.entity, &st, cfg);
            host.block_entity_sync(pos);
        }
    }
}

/// Filter menu rules for the advanced collector (single-item filter slots).
pub struct FilterMenu;

#[mod_api::horizon_part]
impl MenuPart for FilterMenu {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        event.may_place = event.slot < FILTER_SLOTS;
        event.max_stack = 1;
    }
}

fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match a.value {
        CommandArgumentValue::Integer(v) => Some(v),
        _ => None,
    })
}

fn arg_str<'a>(cmd: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::String(s) => Some(s.as_str()),
        _ => None,
    })
}

/// Execute structured `/itemcollectors ...` subcommands against loaded collector block entities.
fn run_command(state: &State, host: &mut dyn ServerHost, command: &CommandInvocation) -> Option<String> {
    if command.literals.first().map(String::as_str) != Some("itemcollectors") {
        return None;
    }
    let dim_name = command
        .dimension
        .id(&*host)
        .unwrap_or_else(|| host.dimension().to_string());
    let level = host.level(&dim_name).or_else(|| host.level(host.dimension()))?;
    run_command_in(state, host, level, command)
}

/// Core command execution parameterized by `level` so tests can run directly against `FakeHost`.
fn run_command_in(
    state: &State,
    host: &mut dyn ServerHost,
    level: LevelRef,
    command: &CommandInvocation,
) -> Option<String> {
    if command.literals.first().map(String::as_str) != Some("itemcollectors") {
        return None;
    }
    let sub = command.literals.get(1).map(String::as_str).unwrap_or("");
    let cfg = state.config;
    let (Some(x), Some(y), Some(z)) = (arg_int(command, "x"), arg_int(command, "y"), arg_int(command, "z")) else {
        return Some("Usage: /itemcollectors <info|range|whitelist|durability|showarea|filter|clearfilter> <x> <y> <z> ...".into());
    };
    let pos = [x, y, z];
    let Some(kind) = game::kind_at(&*host, level, pos) else {
        return Some(format!("No item collector at ({x}, {y}, {z})"));
    };
    let Some(be) = host.block_entity(level, pos) else {
        return Some(format!("Collector block entity not loaded at ({x}, {y}, {z})"));
    };
    let mut nbt = be.data(&*host).unwrap_or_default();
    let facing = game::facing_at(&*host, level, pos);
    let mut st = game::read_state(&*host, &nbt, &[], kind, cfg);

    match sub {
        "info" => Some(st.summary(pos, facing, cfg)),
        "range" => {
            let (Some(rx), Some(ry), Some(rz)) = (arg_int(command, "rx"), arg_int(command, "ry"), arg_int(command, "rz")) else {
                return Some("Usage: /itemcollectors range <x> <y> <z> <rx> <ry> <rz>".into());
            };
            st.set_range_x(rx, cfg);
            st.set_range_y(ry, cfg);
            st.set_range_z(rz, cfg);
            game::write_state(&mut nbt, &st);
            let _ = be.merge_data(host, nbt);
            host.block_entity_sync(pos);
            Some(format!(
                "Set range at ({x}, {y}, {z}) to ({}, {}, {})",
                st.range_x, st.range_y, st.range_z
            ))
        }
        "whitelist" => {
            if !kind.has_filter(cfg) {
                return Some("Basic collector does not have a filter enabled".into());
            }
            let Some(val) = arg_str(command, "enabled").and_then(rules::parse_bool) else {
                return Some("Usage: /itemcollectors whitelist <x> <y> <z> <true|false>".into());
            };
            st.filter_whitelist = val;
            game::write_state(&mut nbt, &st);
            let _ = be.merge_data(host, nbt);
            host.block_entity_sync(pos);
            Some(format!(
                "Collector at ({x}, {y}, {z}) mode set to {}",
                if val { "whitelist" } else { "blacklist" }
            ))
        }
        "durability" => {
            if !kind.has_filter(cfg) {
                return Some("Basic collector does not have a filter enabled".into());
            }
            let Some(val) = arg_str(command, "enabled").and_then(rules::parse_bool) else {
                return Some("Usage: /itemcollectors durability <x> <y> <z> <true|false>".into());
            };
            st.filter_durability = val;
            game::write_state(&mut nbt, &st);
            let _ = be.merge_data(host, nbt);
            host.block_entity_sync(pos);
            Some(format!("Collector at ({x}, {y}, {z}) durability matching set to {val}"))
        }
        "showarea" => {
            let Some(val) = arg_str(command, "enabled").and_then(rules::parse_bool) else {
                return Some("Usage: /itemcollectors showarea <x> <y> <z> <true|false>".into());
            };
            st.show_area = val;
            game::write_state(&mut nbt, &st);
            let _ = be.merge_data(host, nbt);
            host.block_entity_sync(pos);
            Some(format!("Collector at ({x}, {y}, {z}) show_area set to {val}"))
        }
        "filter" => {
            if !kind.has_filter(cfg) {
                return Some("Basic collector does not have a filter enabled".into());
            }
            let Some(slot_i) = arg_int(command, "slot") else {
                return Some("Usage: /itemcollectors filter <x> <y> <z> <slot 0-8> <item_id>".into());
            };
            if slot_i < 0 || slot_i as usize >= FILTER_SLOTS {
                return Some(format!("Filter slot must be 0..{}", FILTER_SLOTS - 1));
            }
            let Some(item_id) = arg_str(command, "item") else {
                return Some("Usage: /itemcollectors filter <x> <y> <z> <slot 0-8> <item_id>".into());
            };
            if !rules::is_valid_id(item_id) {
                return Some(format!("Invalid item id: {item_id}"));
            }
            let slot = slot_i as usize;
            let entry = FilterEntry::simple(item_id);
            game::write_nbt_filter_slot(&mut nbt, slot, Some(entry));
            let _ = be.merge_data(host, nbt);
            host.block_entity_sync(pos);
            Some(format!("Set filter slot {slot} at ({x}, {y}, {z}) to {item_id}"))
        }
        "clearfilter" => {
            if !kind.has_filter(cfg) {
                return Some("Basic collector does not have a filter enabled".into());
            }
            let Some(slot_i) = arg_int(command, "slot") else {
                return Some("Usage: /itemcollectors clearfilter <x> <y> <z> <slot 0-8>".into());
            };
            if slot_i < 0 || slot_i as usize >= FILTER_SLOTS {
                return Some(format!("Filter slot must be 0..{}", FILTER_SLOTS - 1));
            }
            let slot = slot_i as usize;
            game::write_nbt_filter_slot(&mut nbt, slot, None);
            let _ = be.merge_data(host, nbt);
            host.block_entity_sync(pos);
            Some(format!("Cleared filter slot {slot} at ({x}, {y}, {z})"))
        }
        _ => Some("Unknown subcommand. Use info, range, whitelist, durability, showarea, filter, or clearfilter.".into()),
    }
}

#[mod_api::horizon_mod]
impl Hooks for Itemcollectors {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let basic_be = r
            .block_entity_type("basic_collector")
            .blocks(&[BASIC_COLLECTOR])
            .build();
        let adv_be = r
            .block_entity_type("advanced_collector")
            .blocks(&[ADVANCED_COLLECTOR])
            .build();

        let _ = r.block_entity_part(
            &basic_be,
            CollectorPart { kind: CollectorKind::Basic, state: self.state.clone() },
        );
        let _ = r.block_entity_part(
            &adv_be,
            CollectorPart { kind: CollectorKind::Advanced, state: self.state.clone() },
        );

        let basic_key = r.block_key(BASIC_COLLECTOR);
        r.block_container(&basic_key, basic_container());
        let adv_key = r.block_key(ADVANCED_COLLECTOR);
        r.block_container(&adv_key, advanced_container());

        r.menu_part(ui::ADVANCED_MENU_ID, FilterMenu);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.state, host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn submit_custom_geometry(
        &self,
        host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        self.state.previews.draw(host.dimension(), &mut *event.draw);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_block_entities_and_containers_cleanly() {
        let entries = vec![ModEntry::new("itemcollectors", Box::new(Itemcollectors::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            assert_eq!(basic_container().slots, 0);
            assert_eq!(advanced_container().slots, FILTER_SLOTS);
            assert_eq!(
                basic_container().menu.as_deref(),
                Some("itemcollectors:basic_collector")
            );
            assert_eq!(
                advanced_container().menu.as_deref(),
                Some("itemcollectors:advanced_collector")
            );
            let _ = host;
        });
    }

    #[test]
    fn nbt_state_round_trip_preserves_all_fields() {
        let entries = vec![ModEntry::new("itemcollectors", Box::new(Itemcollectors::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            let cfg = CollectorConfig::default();
            let mut st = rules::CollectorState::with_config(CollectorKind::Advanced, cfg);
            st.set_range_x(6, cfg);
            st.set_range_y(2, cfg);
            st.set_range_z(7, cfg);
            st.filter_whitelist = true;
            st.filter_durability = false;
            st.show_area = true;
            st.set_filter_slot(0, Some(FilterEntry::new("minecraft:diamond_block", "dmg=0")));
            st.set_filter_slot(8, Some(FilterEntry::simple("minecraft:iron_ingot")));

            let mut nbt = Compound::new();
            game::write_state(&mut nbt, &st);
            let restored = game::read_state(&host, &nbt, &[], CollectorKind::Advanced, cfg);
            assert_eq!(restored, st);

            let update = game::build_update_tag(&nbt, CollectorKind::Advanced, cfg);
            assert_eq!(game::nbt_int(&update, rules::NBT_RANGE_X), Some(6));
            assert_eq!(game::nbt_int(&update, rules::NBT_RANGE_Y), Some(2));
            assert_eq!(game::nbt_int(&update, rules::NBT_RANGE_Z), Some(7));
            assert_eq!(game::nbt_bool(&update, rules::NBT_SHOW_AREA), Some(true));
        });
    }

    #[test]
    fn ui_click_mapping_matches_server_actions() {
        let basic_x_inc = ui::click_button(CollectorKind::Basic, [116.0, 28.0]);
        assert_eq!(
            basic_x_inc.and_then(CollectorAction::from_button_id),
            Some(CollectorAction::AdjustRange(rules::Axis::X, 1))
        );
        let basic_wl = ui::click_button(CollectorKind::Basic, [140.0, 28.0]);
        assert_eq!(basic_wl, None);

        let adv_wl = ui::click_button(CollectorKind::Advanced, [140.0, 28.0]);
        assert_eq!(
            adv_wl.and_then(CollectorAction::from_button_id),
            Some(CollectorAction::ToggleWhitelist)
        );
        let adv_dur = ui::click_button(CollectorKind::Advanced, [140.0, 46.0]);
        assert_eq!(
            adv_dur.and_then(CollectorAction::from_button_id),
            Some(CollectorAction::ToggleDurability)
        );
        let adv_area = ui::click_button(CollectorKind::Advanced, [40.0, 82.0]);
        assert_eq!(
            adv_area.and_then(CollectorAction::from_button_id),
            Some(CollectorAction::ToggleShowArea)
        );
    }

    #[test]
    fn command_parses_and_handles_missing_collector_honestly() {
        let entries = vec![ModEntry::new("itemcollectors", Box::new(Itemcollectors::default()))];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = FakeHost::new();
            let state = State::default();
            let level = host.level.level();
            let dim = level.dimension();
            let cmd = CommandInvocation::new(
                vec!["itemcollectors".into(), "info".into()],
                vec![
                    CommandArgument::new("x".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Integer(0)),
                ],
                dim,
                [0.0, 64.0, 0.0],
            );
            let msg = run_command_in(&state, &mut host, level, &cmd);
            assert!(msg.is_some());
            assert!(msg.unwrap().contains("No item collector at (0, 64, 0)"));

            let other = CommandInvocation::new(vec!["say".into()], vec![], dim, [0.0, 64.0, 0.0]);
            assert!(run_command_in(&state, &mut host, level, &other).is_none());
        });
    }

    #[test]
    fn facing_conversions_and_screen_layouts_are_consistent() {
        for d in Direction::ALL {
            let placed = game::facing_from_clicked(d);
            assert_eq!(game::direction_from_facing(placed.opposite()), d);
        }
        let basic = ui::basic_screen();
        assert_eq!(basic.slots.len(), 0);
        assert!(basic.own_background && basic.own_labels);

        let adv = ui::advanced_screen();
        assert_eq!(adv.slots.len(), FILTER_SLOTS);
        assert!(adv.slots.iter().all(Option::is_some));
        assert!(adv.own_background && adv.own_labels);
        assert!(adv.inventory_y > 120.0);
    }

    #[test]
    fn preview_cache_updates_and_clears() {
        let cache = PreviewCache::default();
        let mut tag = Compound::new();
        tag.insert(rules::NBT_SHOW_AREA.into(), Tag::Byte(1));
        tag.insert(rules::NBT_RANGE_X.into(), Tag::Int(4));
        tag.insert(rules::NBT_RANGE_Y.into(), Tag::Int(2));
        tag.insert(rules::NBT_RANGE_Z.into(), Tag::Int(5));
        cache.update("minecraft:overworld", [1, 64, -3], &tag);
        tag.insert(rules::NBT_SHOW_AREA.into(), Tag::Byte(0));
        cache.update("minecraft:overworld", [1, 64, -3], &tag);
        cache.clear();
    }

    #[test]
    fn commands_list_uses_valid_horizon_typed_args() {
        for usage in COMMANDS {
            assert!(usage.starts_with("itemcollectors "));
            assert!(!usage.contains(":int>"), "use :integer, not :int in {usage}");
            assert!(!usage.contains("<item:word>"), "use :id for item ids in {usage}");
        }
    }
}
