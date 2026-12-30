//! Horizon port of PotionsMaster (`potionsmaster`).
//!
//! Clean-room Rust rewrite matching ATM10 Aeronautics behavior:
//! - Mortar block (`potionsmaster:tile_mortar`), Pestle (`potionsmaster:pestle`), Ender Powder,
//!   and cure foods (`bezoar`, `gallbladder`, `activated_charcoal`).
//! - 22 OreSight ore entries with base & calcinated powders, beneficial mob effects, and
//!   2500-tick (125s) potions brewed from Mundane Potions.
//! - Real through-walls OreSight X-ray outlines rendered in `render_level_stage(AfterLevel)`
//!   using `WorldDrawContext::lines` and `WorldDepth::ThroughWalls`.
//! - Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.

mod game;
mod optional_data;
pub mod rules;

use mod_api::*;
use rules::{OreHit, OreSpec};
use std::sync::{Arc, Mutex};

/// Client-side cache of active OreSight scan results.
#[derive(Default)]
struct ClientScanState {
    last_pos: Option<[f64; 3]>,
    active_ores: Vec<&'static str>,
    ticks_since_scan: u32,
    hits: Vec<OreHit>,
    dirty: bool,
}

impl ClientScanState {
    fn clear(&mut self) {
        self.last_pos = None;
        self.active_ores.clear();
        self.ticks_since_scan = 0;
        self.hits.clear();
        self.dirty = false;
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}

/// Shared state across hooks and Parts.
#[derive(Default)]
pub struct State {
    scan: Mutex<ClientScanState>,
}

/// ItemPart for reusable Mortar & Pestle tools that return themselves in crafting grids.
struct CraftingToolPart {
    item_id: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for CraftingToolPart {
    fn crafting_remainder(&self, _host: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        if rules::is_crafting_tool(self.item_id) && event.remainder.is_none() {
            *event.remainder = Some(event.stack.clone());
        }
    }
}

#[derive(Default)]
pub struct Potionsmaster {
    state: Arc<State>,
}

impl Potionsmaster {
    fn collect_active_client_ores(host: &dyn ClientHost, living: LivingRef) -> Vec<&'static OreSpec> {
        let Some(effects) = living.effects(host) else {
            return Vec::new();
        };
        let mut active: Vec<&'static OreSpec> = Vec::new();
        for eff in effects {
            let id = eff.id.id(host);
            if let Some(spec) = rules::find_ore_by_effect_id(&id)
                && !active.iter().any(|existing| existing.entry_name == spec.entry_name)
            {
                active.push(spec);
            }
        }
        active.sort_by_key(|spec| spec.entry_name);
        active
    }

    fn handle_command(&self, host: &mut dyn ServerHost, source: &CommandSource, cmd: &CommandInvocation) -> bool {
        let path: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
        match path.as_slice() {
            ["potionsmaster", "list"] => {
                let names: Vec<&str> = rules::ORES.iter().map(|s| s.entry_name).collect();
                game::reply_command(
                    host,
                    source,
                    format!(
                        "PotionsMaster OreSight entries ({}): {}",
                        names.len(),
                        names.join(", ")
                    ),
                );
                true
            }
            ["potionsmaster", "info", ..] => {
                let Some(ore_arg) = cmd.arguments.iter().find(|a| a.name == "ore") else {
                    game::reply_command(host, source, "Usage: /potionsmaster info <ore:id>");
                    return true;
                };
                let ore_text = format_arg_text(&ore_arg.value);
                match rules::find_ore(&ore_text) {
                    Some(spec) => game::reply_command(host, source, rules::format_ore_info(spec)),
                    None => game::reply_command(
                        host,
                        source,
                        format!("Unknown PotionsMaster ore: {ore_text}"),
                    ),
                }
                true
            }
            ["potionsmaster", "scan", ..] => {
                let Some(ore_arg) = cmd.arguments.iter().find(|a| a.name == "ore") else {
                    game::reply_command(host, source, "Usage: /potionsmaster scan <ore:id>");
                    return true;
                };
                let ore_text = format_arg_text(&ore_arg.value);
                let Some(spec) = rules::find_ore(&ore_text) else {
                    game::reply_command(
                        host,
                        source,
                        format!("Unknown PotionsMaster ore: {ore_text}"),
                    );
                    return true;
                };
                let Some(dim_id) = cmd.dimension.id(host) else {
                    game::reply_command(host, source, "Unknown dimension for scan.");
                    return true;
                };
                let Some(level) = host.level(&dim_id) else {
                    game::reply_command(host, source, "No loaded level for scan.");
                    return true;
                };
                let hits = game::scan_level_ores(
                    host,
                    level,
                    cmd.position,
                    &[spec],
                    rules::ORE_SIGHT_RADIUS,
                    64,
                );
                if let Some(nearest) = hits.first() {
                    let dist = rules::dist_sq_to_block(cmd.position, nearest.pos).sqrt();
                    game::reply_command(
                        host,
                        source,
                        format!(
                            "Found {} {} ore block(s) within {} blocks. Nearest: [{}, {}, {}] ({:.1}m)",
                            hits.len(),
                            spec.display_name,
                            rules::ORE_SIGHT_RADIUS,
                            nearest.pos[0],
                            nearest.pos[1],
                            nearest.pos[2],
                            dist,
                        ),
                    );
                } else {
                    game::reply_command(
                        host,
                        source,
                        format!(
                            "Found 0 {} ore blocks within {} blocks.",
                            spec.display_name,
                            rules::ORE_SIGHT_RADIUS,
                        ),
                    );
                }
                true
            }
            _ => false,
        }
    }
}

fn register_brewing_reagents(additions: &mut Vec<RecipePropertyAddition>) {
    additions.push(RecipePropertyAddition::new(
        "minecraft:brewing_reagent",
        rules::all_calcinated_powder_ids(),
    ));
}

fn format_arg_text(value: &CommandArgumentValue) -> String {
    match value {
        CommandArgumentValue::Id(id) => id.to_string(),
        CommandArgumentValue::String(s) => s.clone(),
        other => format!("{other:?}"),
    }
}

#[mod_api::horizon_mod]
impl Hooks for Potionsmaster {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let pestle_key = r.item_key("potionsmaster:pestle");
        r.item_part(
            pestle_key,
            CraftingToolPart {
                item_id: "potionsmaster:pestle",
            },
        );
        let mortar_key = r.item_key("potionsmaster:tile_mortar");
        r.item_part(
            mortar_key,
            CraftingToolPart {
                item_id: "potionsmaster:tile_mortar",
            },
        );
    }

    fn data_pack_files(&self, host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        let loaded_mods = host.loaded_mod_ids();
        event
            .files
            .extend(optional_data::build_data_pack_files(&loaded_mods));
    }

    fn recipe_property_sets(
        &self,
        _context: &dyn DataLoadContext,
        event: &mut RecipePropertySetsEvent<'_>,
    ) {
        register_brewing_reagents(event.additions);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("potionsmaster list"));
        event.commands.push(Command::new("potionsmaster info <ore:id>"));
        event.commands.push(Command::new("potionsmaster scan <ore:id>"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if self.handle_command(host, event.source, event.command) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn living_entity_use_item_finish(
        &self,
        mut host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        // Belt-and-suspenders alongside native minecraft:consumable remove_effects component.
        let HostSide::Server(server) = host.reborrow() else {
            return;
        };
        let item_id = event.stack.item().id(server);
        let Some(cured) = rules::cured_effect(&item_id) else {
            return;
        };
        let Some(entity_id) = event.entity.and_then(|id| u32::try_from(id).ok()) else {
            return;
        };
        let Some(effect_key) = server.effect_key(cured) else {
            return;
        };
        let Some(entity) = server.entity(entity_id) else {
            return;
        };
        let Some(living) = server.living(entity) else {
            return;
        };
        if living.potion_affected(server, effect_key) {
            let _ = living.remove_effect(server, effect_key);
        }
    }

    fn mob_effect_expired(&self, host: &dyn Host, event: &mut MobEffectExpiredEvent) -> Flow {
        if rules::find_ore_by_effect_id(&event.effect.id(host)).is_some()
            && let Ok(mut scan) = self.state.scan.lock()
        {
            scan.mark_dirty();
        }
        Flow::Continue
    }

    fn mob_effect_remove(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MobEffectRemoveEvent,
    ) -> Flow {
        if rules::find_ore_by_effect_id(&event.effect.id(host)).is_some()
            && let Ok(mut scan) = self.state.scan.lock()
        {
            scan.mark_dirty();
        }
        Flow::Continue
    }

    fn client_disconnecting(&self, _host: &dyn ClientHost, _event: &mut ClientDisconnectingEvent) {
        if let Ok(mut scan) = self.state.scan.lock() {
            scan.clear();
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        let Some(player) = host.local_player() else {
            if let Ok(mut scan) = self.state.scan.lock()
                && (!scan.hits.is_empty() || !scan.active_ores.is_empty())
            {
                scan.clear();
            }
            return;
        };
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let Some(origin) = player.entity().position(host) else {
            return;
        };
        let active_ores = Self::collect_active_client_ores(host, living);
        if active_ores.is_empty() {
            if let Ok(mut scan) = self.state.scan.lock()
                && (!scan.hits.is_empty() || !scan.active_ores.is_empty())
            {
                scan.clear();
            }
            return;
        }
        let ore_names: Vec<&'static str> = active_ores.iter().map(|s| s.entry_name).collect();
        let should_scan = {
            let Ok(mut scan) = self.state.scan.lock() else {
                return;
            };
            scan.ticks_since_scan = scan.ticks_since_scan.saturating_add(1);
            scan.dirty
                || rules::should_rescan(
                    scan.last_pos,
                    &scan.active_ores,
                    origin,
                    &ore_names,
                    scan.ticks_since_scan,
                )
        };
        if !should_scan {
            return;
        }
        let Some(level) = host.client_session().client_level() else {
            return;
        };
        // Keep CPU scan & client memory lean; render_level_stage additionally respects exact line capacity.
        let hits = game::scan_level_ores(
            host,
            level,
            origin,
            &active_ores,
            rules::ORE_SIGHT_RADIUS,
            256,
        );
        if let Ok(mut scan) = self.state.scan.lock() {
            scan.last_pos = Some(origin);
            scan.active_ores = ore_names;
            scan.ticks_since_scan = 0;
            scan.hits = hits;
            scan.dirty = false;
        }
    }

    fn render_level_stage(&self, _host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterLevel {
            return;
        }
        let usage = event.draw.usage();
        let max_boxes = rules::line_budget_to_max_boxes(usage.lines, usage.line_capacity);
        if max_boxes == 0 {
            return;
        }
        let lines = {
            let Ok(scan) = self.state.scan.lock() else {
                return;
            };
            if scan.hits.is_empty() {
                return;
            }
            let slice = &scan.hits[..scan.hits.len().min(max_boxes)];
            game::box_edges_to_world_lines(slice, 0xE6, 2.0)
        };
        let _ = event.draw.lines(&lines);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "potionsmaster",
            Box::new(Potionsmaster::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(rules::ORES.len(), 22);
        });
    }

    #[test]
    fn registers_expected_commands_and_parts() {
        let mod_impl = Potionsmaster::default();
        let mut host = FakeHost::new();
        let mut commands = Vec::new();
        let mut event = RegisterCommandsEvent {
            commands: &mut commands,
        };
        mod_impl.register_commands(&mut host, &mut event);
        assert_eq!(commands.len(), 3);
    }

    #[test]
    fn client_disconnect_clears_ore_sight_cache() {
        let mod_impl = Potionsmaster::default();
        {
            let mut s = mod_impl.state.scan.lock().unwrap();
            s.active_ores = vec!["diamond"];
            s.hits = vec![OreHit {
                pos: [2, 12, -3],
                color_rgb: 0x3DDBE3,
            }];
            s.last_pos = Some([0.0, 12.0, 0.0]);
        }
        let host = FakeHost::new();
        let mut ev = ClientDisconnectingEvent {};
        mod_impl.client_disconnecting(&host, &mut ev);
        let s = mod_impl.state.scan.lock().unwrap();
        assert!(s.hits.is_empty());
        assert!(s.active_ores.is_empty());
        assert!(s.last_pos.is_none());
    }

    #[test]
    fn handle_command_list_and_info() {
        let mod_impl = Potionsmaster::default();
        let mut host = FakeHost::new();
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let list_inv = CommandInvocation::new(
            vec!["potionsmaster".into(), "list".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(mod_impl.handle_command(&mut host, &source, &list_inv));

        let info_inv = CommandInvocation::new(
            vec!["potionsmaster".into(), "info".into()],
            vec![CommandArgument::new(
                "ore".into(),
                CommandArgumentValue::Id(Identifier::parse("potionsmaster:diamond").unwrap()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(mod_impl.handle_command(&mut host, &source, &info_inv));
    }

    #[test]
    fn wireframe_lines_are_through_walls_and_exact_count() {
        let hits = vec![
            OreHit {
                pos: [1, 2, 3],
                color_rgb: 0x3DDBE3,
            },
            OreHit {
                pos: [4, 5, 6],
                color_rgb: 0xD4AF37,
            },
        ];
        let lines = game::box_edges_to_world_lines(&hits, 0xE6, 2.0);
        assert_eq!(lines.len(), 24);
        assert_eq!(lines[0].color, 0xE63D_DBE3);
        assert_eq!(lines[12].color, 0xE6D4_AF37);
        assert_eq!(lines[0].depth, WorldDepth::ThroughWalls);
    }

    #[test]
    fn client_scan_state_marks_dirty_and_clears() {
        let state = State::default();
        {
            let mut s = state.scan.lock().unwrap();
            s.last_pos = Some([0.0, 64.0, 0.0]);
            s.active_ores = vec!["diamond"];
            s.hits = vec![OreHit {
                pos: [1, 10, 1],
                color_rgb: 0x3DDBE3,
            }];
            s.mark_dirty();
            assert!(s.dirty);
            s.clear();
            assert!(s.hits.is_empty());
            assert!(s.active_ores.is_empty());
            assert!(s.last_pos.is_none());
            assert!(!s.dirty);
        }
    }

    #[test]
    fn data_pack_files_emits_brewing_and_gates_cross_mod_recipes() {
        let standalone = optional_data::build_data_pack_files(&["minecraft".into(), "potionsmaster".into()]);
        // 22 ores * 3 brewing tiers (base, splash, lingering) = 66 files, 0 unresolved cross-mod recipes.
        assert_eq!(standalone.len(), 66);
        assert!(standalone.iter().all(|(k, _)| k.starts_with("recipe/minecraft:brewing/potionsmaster_")));
        let (_, base_bytes) = standalone
            .iter()
            .find(|(k, _)| k == "recipe/minecraft:brewing/potionsmaster_diamond_sight_base")
            .expect("diamond base brewing recipe");
        let base_json = std::str::from_utf8(base_bytes).unwrap();
        assert!(base_json.contains("\"type\":\"minecraft:brewing\""));
        assert!(base_json.contains("potionsmaster:calcinated_diamond_oresight_powder"));
        assert!(base_json.contains("potionsmaster:diamond_sight_potion"));

        let with_atm = optional_data::build_data_pack_files(&[
            "minecraft".into(),
            "potionsmaster".into(),
            "allthemodium".into(),
            "alltheores".into(),
        ]);
        assert_eq!(with_atm.len(), 66 + 12);
        let (_, atm_bytes) = with_atm
            .iter()
            .find(|(k, _)| k == "recipe/potionsmaster:allthemodium_oresight_powder")
            .expect("allthemodium recipe when mod loaded");
        let atm_json = std::str::from_utf8(atm_bytes).unwrap();
        assert!(atm_json.contains("allthemodium:raw_allthemodium"));
        assert!(!atm_json.contains("#c:ores/"));

        let mut files = Vec::new();
        files.extend(optional_data::build_data_pack_files(&["minecraft".into(), "potionsmaster".into()]));
        assert_eq!(files.len(), 66);
        assert!(files.iter().all(|(k, _)| {
            let body = std::str::from_utf8(k.as_bytes()).unwrap_or("");
            body.starts_with("recipe/minecraft:brewing/")
        }));
        assert!(files.iter().all(|(_, bytes)| {
            let text = std::str::from_utf8(bytes).unwrap();
            text.starts_with('{') && text.ends_with('}')
        }));
    }

    #[test]
    fn brewing_reagent_property_set_includes_all_calcinated_powders() {
        let mut additions = Vec::new();
        register_brewing_reagents(&mut additions);
        assert_eq!(additions.len(), 1);
        assert_eq!(additions[0].set, "minecraft:brewing_reagent");
        assert_eq!(additions[0].items.len(), 22);
        assert!(additions[0].items.contains(&"potionsmaster:calcinated_diamond_oresight_powder".to_string()));
        assert!(additions[0].items.contains(&"potionsmaster:calcinated_zinc_oresight_powder".to_string()));
    }

    #[test]
    fn handle_command_aliases_errors_and_scan() {
        let mod_impl = Potionsmaster::default();
        let mut host = FakeHost::new();
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let alias_inv = CommandInvocation::new(
            vec!["potionsmaster".into(), "info".into()],
            vec![CommandArgument::new(
                "ore".into(),
                CommandArgumentValue::String("netherite".into()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 100.0, 0.0],
        );
        assert!(mod_impl.handle_command(&mut host, &source, &alias_inv));

        let unknown_inv = CommandInvocation::new(
            vec!["potionsmaster".into(), "info".into()],
            vec![CommandArgument::new(
                "ore".into(),
                CommandArgumentValue::Id(Identifier::parse("potionsmaster:nonexistent").unwrap()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 100.0, 0.0],
        );
        assert!(mod_impl.handle_command(&mut host, &source, &unknown_inv));

        let scan_unknown = CommandInvocation::new(
            vec!["potionsmaster".into(), "scan".into()],
            vec![CommandArgument::new(
                "ore".into(),
                CommandArgumentValue::String("not_an_ore".into()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 100.0, 0.0],
        );
        assert!(mod_impl.handle_command(&mut host, &source, &scan_unknown));

        let unrelated = CommandInvocation::new(
            vec!["other".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0, 100.0, 0.0],
        );
        assert!(!mod_impl.handle_command(&mut host, &source, &unrelated));
    }
}
