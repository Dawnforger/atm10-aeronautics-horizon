//! Horizon port of Universal Sawmill (`sawmill`).
//!
//! Clean-room Rust rewrite following Occultism's architecture:
//! - Pure rules, cost math, recipe catalog, carpenter trades, and menu state live in `rules.rs`.
//! - Thin Horizon host helpers live in `game.rs`.
//! - Hooks, Parts, blocks, villager profession, commands, and menu interaction live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{SawmillConfig, SawmillMenuState, WoodcuttingRecipe};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// Slash commands exposed by Universal Sawmill.
///
/// Uses Horizon 26.4.1 typed arguments (`<name:id>`, `<name:integer>`).
pub const COMMANDS: &[&str] = &[
    "sawmill stats",
    "sawmill config",
    "sawmill trades",
    "sawmill open",
    "sawmill recipes <item:id>",
    "sawmill cut <item:id> <output:id>",
    "sawmill cut <item:id> <output:id> <count:integer>",
];

/// Shared mod state across hooks and block parts.
pub struct State {
    config: SawmillConfig,
    catalog: Vec<WoodcuttingRecipe>,
    open_menus: Mutex<HashMap<u128, (SawmillMenuState, [i32; 3])>>,
}

impl Default for State {
    fn default() -> Self {
        let config = SawmillConfig::default();
        let catalog = rules::build_catalog(&config);
        Self {
            config,
            catalog,
            open_menus: Mutex::new(HashMap::new()),
        }
    }
}

/// Build the `sawmill:sawmill` block declaration with exact properties and VoxelShapes
/// matching upstream `SawmillBlock` bytecode (`destroyTime=2.5`, `explosionResistance=2.5`,
/// `MapColor.WOOD=13`, `NoteBlockInstrument.BASS`, `SoundType.WOOD`, `noOcclusion`).
pub fn sawmill_block_decl() -> Block {
    let mut b = Block::new(rules::SAWMILL_BLOCK, "minecraft:stonecutter");
    b.properties = BlockProperties {
        hardness: Some(2.5),
        explosion_resistance: Some(2.5),
        map_color: Some(13), // MapColor.WOOD
        instrument: Some(NoteInstrument::Bass),
        sounds: Some("minecraft:oak_planks".to_string()),
        occludes: Some(false),
        ..BlockProperties::default()
    };
    b.state_properties
        .insert("bottom".to_string(), BlockStateProperty::Boolean);
    b.default_state
        .insert("bottom".to_string(), "true".to_string());
    b.default_state
        .insert("facing".to_string(), "north".to_string());

    let mut values = BTreeMap::new();
    for facing in ["north", "south", "east", "west"] {
        for bottom in [true, false] {
            let key = format!("{facing},{bottom}");
            values.insert(key, rules::block_boxes(facing, bottom).to_vec());
        }
    }
    let shapes = BlockShapes {
        properties: vec!["facing".to_string(), "bottom".to_string()],
        values,
        default: Some(rules::block_boxes("north", true).to_vec()),
    };
    b.shapes = Some(shapes.clone());
    b.collision_shapes = Some(shapes);
    b
}

/// Build the `sawmill:carpenter` villager profession declaration with levels 1–5 trade sets.
pub fn carpenter_profession_decl() -> ProfessionDefinition {
    let poi = PoiKey(Identifier::parse(rules::CARPENTER_POI).expect("valid poi id"));
    let trades = rules::CARPENTER_TRADE_SETS
        .iter()
        .map(|(lvl, id)| (*lvl, TradeSetKey(Identifier::parse(id).expect("valid trade set id"))))
        .collect();
    ProfessionDefinition {
        key: ProfessionKey(
            Identifier::parse(rules::CARPENTER_PROFESSION).expect("valid profession id"),
        ),
        workstations: vec![ProfessionWorkstation {
            poi: poi.clone(),
            block: Identifier::parse(rules::SAWMILL_BLOCK).expect("valid block id"),
            properties: Vec::new(),
        }],
        held_poi: vec![poi.clone()],
        acquirable_poi: vec![poi],
        requested_items: Vec::new(),
        secondary_blocks: Vec::new(),
        // Omitted on server so headless/server-only runs without the client-only jar never fail UnknownSound.
        work_sound: None,
        trades,
    }
}

/// Render the 54-slot chest menu items for the given `SawmillMenuState`.
fn render_menu_items(
    host: &dyn Host,
    state: &State,
    menu: &mut SawmillMenuState,
    player_uuid: u128,
) -> Vec<Option<ItemStack>> {
    let mut items = vec![None; SawmillMenuState::SLOTS];
    let eff_cfg = menu.effective_config(&state.config);
    let catalog = rules::build_catalog(&eff_cfg);

    let input_count = menu
        .selected_input
        .as_deref()
        .map(|id| game::count_player_item(host, player_uuid, id))
        .unwrap_or(0);

    // Slot 0: Selected input preview
    if let Some(ref input_id) = menu.selected_input {
        let label = format!("Input: {} ({} owned)", input_id, input_count);
        items[SawmillMenuState::SLOT_INPUT] =
            game::icon(host, input_id, (input_count.clamp(1, 64)) as u32, &label);
    } else {
        items[SawmillMenuState::SLOT_INPUT] = game::icon(
            host,
            rules::SAWMILL_BLOCK,
            1,
            "Click any wood item in your inventory",
        );
    }

    // Gather matching recipes for the selected input
    let mut matching: Vec<&WoodcuttingRecipe> = match menu.selected_input.as_deref() {
        Some(input_id) => rules::recipes_for_input(&catalog, input_id),
        None => Vec::new(),
    };
    if state.config.sort_recipes {
        rules::sort_recipes(&mut matching, None);
    }
    menu.clamp_page(matching.len());
    let total_pages = menu.total_pages(matching.len());

    // Control buttons (top row)
    items[SawmillMenuState::SLOT_PREV_PAGE] = game::icon(
        host,
        "minecraft:arrow",
        1,
        &format!("Previous Page ({}/{})", menu.page + 1, total_pages),
    );
    items[SawmillMenuState::SLOT_NEXT_PAGE] = game::icon(
        host,
        "minecraft:spectral_arrow",
        1,
        &format!("Next Page ({}/{})", menu.page + 1, total_pages),
    );
    items[SawmillMenuState::SLOT_CRAFT_MODE] = game::icon(
        host,
        if menu.craft_max {
            "minecraft:iron_axe"
        } else {
            "minecraft:wooden_axe"
        },
        1,
        if menu.craft_max {
            "Craft Mode: MAX stack (click to toggle)"
        } else {
            "Craft Mode: 1x batch (click to toggle)"
        },
    );
    items[SawmillMenuState::SLOT_TOGGLE_PLANKS_ONE] = game::icon(
        host,
        if menu.planks_only_one {
            "minecraft:lime_dye"
        } else {
            "minecraft:gray_dye"
        },
        1,
        &format!("Planks Only 1 Input: {}", menu.planks_only_one),
    );
    items[SawmillMenuState::SLOT_TOGGLE_NON_BLOCKS] = game::icon(
        host,
        if menu.allow_non_blocks {
            "minecraft:lime_dye"
        } else {
            "minecraft:gray_dye"
        },
        1,
        &format!("Allow Non-Blocks: {}", menu.allow_non_blocks),
    );
    items[SawmillMenuState::SLOT_TOGGLE_NON_VARIANTS] = game::icon(
        host,
        if menu.allow_non_variants {
            "minecraft:lime_dye"
        } else {
            "minecraft:gray_dye"
        },
        1,
        &format!("Allow Non-Variants: {}", menu.allow_non_variants),
    );
    items[SawmillMenuState::SLOT_CLOSE] =
        game::icon(host, "minecraft:barrier", 1, "Close Sawmill");

    // Populate results grid (slots 9..54)
    menu.recipes_shown.clear();
    let start = menu.page * SawmillMenuState::RESULTS_PER_PAGE;
    for (i, recipe) in matching
        .iter()
        .skip(start)
        .take(SawmillMenuState::RESULTS_PER_PAGE)
        .enumerate()
    {
        let label = format!(
            "{} ({}x -> {}x)",
            recipe.output, recipe.input_count, recipe.output_count
        );
        items[SawmillMenuState::RESULTS_START + i] =
            game::icon(host, &recipe.output, recipe.output_count as u32, &label);
        menu.recipes_shown.push((
            recipe.output.clone(),
            recipe.input_count,
            recipe.output_count,
            recipe.max_stack,
        ));
    }

    items
}

/// Open the interactive Universal Sawmill menu for `player_uuid`.
fn open_sawmill_menu(
    state: &State,
    host: &mut dyn ServerHost,
    player_uuid: u128,
    pos: [i32; 3],
    preferred_input: Option<String>,
) -> bool {
    let input = preferred_input.filter(|id| state.catalog.iter().any(|r| r.input == *id)).or_else(|| {
        game::first_sawable_input(&*host, player_uuid, &state.catalog)
    });
    let mut menu = SawmillMenuState::new(0, input, &state.config);
    let items = render_menu_items(&*host, state, &mut menu, player_uuid);
    let title = Text::literal("Saw".to_string());
    match host.open_menu(
        player_uuid,
        SawmillMenuState::ROWS,
        title,
        items,
        MenuReplace::CloseFirst,
    ) {
        Ok(Some(window)) => {
            menu.window = window;
            game::lock(&state.open_menus).insert(player_uuid, (menu, pos));
            true
        }
        _ => false,
    }
}

/// Execute a craft action from `menu` for the given recipe `(output_id, in_count, out_count)`.
fn execute_craft(
    host: &mut dyn ServerHost,
    player_uuid: u128,
    pos: [i32; 3],
    input_id: &str,
    output_id: &str,
    in_per_batch: usize,
    out_per_batch: usize,
    requested_batches: usize,
) -> Result<(usize, usize), String> {
    let owned = game::count_player_item(&*host, player_uuid, input_id);
    if owned < in_per_batch {
        return Err(format!(
            "Need at least {}x {} (have {})",
            in_per_batch, input_id, owned
        ));
    }
    let max_batches = owned / in_per_batch;
    let batches = max_batches.min(requested_batches.max(1));
    let total_in = batches * in_per_batch;
    let total_out = batches * out_per_batch;

    game::swap_player_item(
        host,
        player_uuid,
        input_id,
        total_in as u32,
        output_id,
        total_out as u32,
    )?;
    game::play_sound(host, pos, rules::SOUND_TAKE_RESULT, 1.0, 1.0);
    game::play_sound(host, pos, "minecraft:ui.stonecutter.take_result", 0.6, 1.0);
    Ok((total_in, total_out))
}

/// Block behavior attached to `sawmill:sawmill`.
pub struct SawmillPart(pub Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for SawmillPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let face = match event.context.face {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
        };
        let bottom = rules::is_bottom_placement(face, event.context.hit[1]);
        level
            .state_with_property(event.state, "bottom", if bottom { "true" } else { "false" })
            .map(Some)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let opened = open_sawmill_menu(&self.0, host, event.click.player, event.click.pos, None);
        if opened {
            Some(InteractionResult::Success)
        } else {
            None
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held_id = event.click.stack.map(|s| s.item().id(&*host));
        let opened = open_sawmill_menu(
            &self.0,
            host,
            event.click.player,
            event.click.pos,
            held_id,
        );
        if opened {
            Some(InteractionResult::Success)
        } else {
            None
        }
    }
}

/// Helper to extract an identifier/string argument by name from a `CommandInvocation`.
fn arg_id(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name)? {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::ResourceOrTag { id, .. } => Some(id.to_string()),
        _ => None,
    }
}

/// Dispatch `/sawmill` commands. Returns `None` if the command isn't ours.
pub fn run_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Option<String>> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"sawmill") {
        return None;
    }
    let player_uuid = match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    };
    let exec_pos = [
        command.position[0].floor() as i32,
        command.position[1].floor() as i32,
        command.position[2].floor() as i32,
    ];

    match words.get(1).copied() {
        Some("stats") => {
            let msg = format!(
                "Universal Sawmill: {} wood families, {} recipes, {} base carpenter trades (max_discount={:.2}, planks_only_one={})",
                rules::WOOD_FAMILIES.len(),
                state.catalog.len(),
                rules::base_carpenter_trades().len(),
                state.config.max_discount,
                state.config.planks_only_one,
            );
            Some(Some(msg))
        }
        Some("config") => {
            let c = &state.config;
            let msg = format!(
                "Sawmill config: max_discount={:.2}, planks_only_one={}, allow_non_blocks={}, allow_non_variants={}, sort_recipes={}, search_mode={:?}, search_bar_threshold={}, mods_blacklist={:?}, carpenter_house_spawn_rate={:.2}",
                c.max_discount,
                c.planks_only_one,
                c.allow_non_blocks,
                c.allow_non_variants,
                c.sort_recipes,
                c.search_mode,
                c.search_bar_threshold,
                c.mods_blacklist,
                c.carpenter_house_spawn_rate,
            );
            Some(Some(msg))
        }
        Some("trades") => {
            let mut lines = vec![format!(
                "Carpenter trades ({} active, {} total):",
                rules::base_carpenter_trades().len(),
                rules::CARPENTER_TRADES.len()
            )];
            for t in rules::base_carpenter_trades() {
                if t.kind == "log_stripping" {
                    lines.push(format!(
                        "L{}: {} -> {}x {}",
                        t.level, t.price_item, t.offer_count, t.offer_item
                    ));
                } else {
                    lines.push(format!(
                        "L{}: {}x {} -> {}x {}",
                        t.level, t.price_count, t.price_item, t.offer_count, t.offer_item
                    ));
                }
            }
            Some(Some(lines.join(" | ")))
        }
        Some("open") => {
            let Some(player) = player_uuid else {
                return Some(Some("Must be run by a player.".to_string()));
            };
            if open_sawmill_menu(state, host, player, exec_pos, None) {
                Some(Some("Opened Universal Sawmill.".to_string()))
            } else {
                Some(Some("Could not open Sawmill menu.".to_string()))
            }
        }
        Some("recipes") => {
            let Some(item_id) = arg_id(command, "item") else {
                return Some(Some("Usage: /sawmill recipes <item:id>".to_string()));
            };
            let matches = rules::recipes_for_input(&state.catalog, &item_id);
            if matches.is_empty() {
                return Some(Some(format!("No woodcutting recipes for {item_id}.")));
            }
            let preview: Vec<String> = matches
                .iter()
                .take(10)
                .map(|r| format!("{}x {}", r.output_count, r.output))
                .collect();
            let extra = if matches.len() > 10 {
                format!(" (+{} more)", matches.len() - 10)
            } else {
                String::new()
            };
            Some(Some(format!(
                "{} recipes for {}: {}{}",
                matches.len(),
                item_id,
                preview.join(", "),
                extra
            )))
        }
        Some("cut") => {
            let (Some(input_id), Some(output_id)) =
                (arg_id(command, "item"), arg_id(command, "output"))
            else {
                return Some(Some(
                    "Usage: /sawmill cut <item:id> <output:id> [count:integer]".to_string(),
                ));
            };
            let count = match command.argument("count") {
                Some(CommandArgumentValue::Integer(n)) => (*n).max(1) as usize,
                _ => 1,
            };
            let Some(recipe) = rules::find_recipe(&state.catalog, &input_id, &output_id) else {
                return Some(Some(format!(
                    "No sawmill recipe for {input_id} -> {output_id}."
                )));
            };
            let Some(player) = player_uuid else {
                // Non-player sender (e.g. console probe): report exact ratio cleanly.
                let needed = recipe.input_count * count;
                let produced = recipe.output_count * count;
                return Some(Some(format!(
                    "Recipe preview: {}x {} -> {}x {}",
                    needed, recipe.input, produced, recipe.output
                )));
            };
            match execute_craft(
                host,
                player,
                exec_pos,
                &input_id,
                &output_id,
                recipe.input_count,
                recipe.output_count,
                count,
            ) {
                Ok((in_used, out_made)) => Some(Some(format!(
                    "Cut {}x {} into {}x {}.",
                    in_used, input_id, out_made, output_id
                ))),
                Err(e) => Some(Some(e)),
            }
        }
        _ => Some(Some(
            "Commands: /sawmill stats | config | trades | open | recipes <item:id> | cut <item:id> <output:id> [count:integer]"
                .to_string(),
        )),
    }
}

#[derive(Default)]
pub struct Sawmill {
    s: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Sawmill {
    fn blocks(&self, _context: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        event.blocks.push(sawmill_block_decl());
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let block = r.block_key(rules::SAWMILL_BLOCK);
        let _ = r.block_part(block, SawmillPart(self.s.clone()));
    }

    fn register_villager_professions(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterVillagerProfessionsEvent<'_>,
    ) {
        event.professions.register(carpenter_profession_decl());
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match run_command(&self.s, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                if let Some(line) = line {
                    let _ = host.commands().feedback(Text::literal(line));
                }
                Flow::Cancel
            }
        }
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        let (mut menu, pos) = {
            let guard = game::lock(&self.s.open_menus);
            let Some((m, pos)) = guard.get(&event.uuid) else {
                return;
            };
            if m.window != event.window {
                return;
            }
            (m.clone(), *pos)
        };

        let slot = event.slot;
        if slot < 0 {
            return;
        }
        let slot_usize = slot as usize;
        let mut needs_refresh = false;

        if slot_usize == SawmillMenuState::SLOT_CLOSE {
            host.close_menu(event.uuid);
            return;
        } else if slot_usize == SawmillMenuState::SLOT_PREV_PAGE {
            if menu.page > 0 {
                menu.page -= 1;
                needs_refresh = true;
            }
            game::play_sound(host, pos, rules::SOUND_SELECT_RECIPE, 0.8, 1.0);
        } else if slot_usize == SawmillMenuState::SLOT_NEXT_PAGE {
            menu.page += 1;
            needs_refresh = true;
            game::play_sound(host, pos, rules::SOUND_SELECT_RECIPE, 0.8, 1.0);
        } else if slot_usize == SawmillMenuState::SLOT_CRAFT_MODE {
            menu.craft_max = !menu.craft_max;
            needs_refresh = true;
            game::play_sound(host, pos, rules::SOUND_SELECT_RECIPE, 0.8, 1.1);
        } else if slot_usize == SawmillMenuState::SLOT_TOGGLE_PLANKS_ONE {
            menu.planks_only_one = !menu.planks_only_one;
            menu.page = 0;
            needs_refresh = true;
        } else if slot_usize == SawmillMenuState::SLOT_TOGGLE_NON_BLOCKS {
            menu.allow_non_blocks = !menu.allow_non_blocks;
            menu.page = 0;
            needs_refresh = true;
        } else if slot_usize == SawmillMenuState::SLOT_TOGGLE_NON_VARIANTS {
            menu.allow_non_variants = !menu.allow_non_variants;
            menu.page = 0;
            needs_refresh = true;
        } else if let Some((out_id, in_count, out_count, max_stack)) =
            menu.recipe_at_slot(slot_usize).cloned()
        {
            if let Some(input_id) = menu.selected_input.clone() {
                let batches = if menu.craft_max || event.button == 1 || event.mode == 1 {
                    max_stack / out_count.max(1)
                } else {
                    1
                }
                .max(1);
                match execute_craft(
                    host,
                    event.uuid,
                    pos,
                    &input_id,
                    &out_id,
                    in_count,
                    out_count,
                    batches,
                ) {
                    Ok((used, made)) => {
                        game::tell(
                            host,
                            event.uuid,
                            format!("Cut {used}x {input_id} -> {made}x {out_id}"),
                        );
                    }
                    Err(msg) => {
                        game::tell(host, event.uuid, msg);
                    }
                }
                needs_refresh = true;
            }
        } else if slot_usize >= SawmillMenuState::SLOTS {
            // Player clicked a slot in their own inventory section: select it as the sawmill input.
            if let Some(menu_ref) = host.menu(event.uuid, event.window) {
                if let Some(Some(stack)) = menu_ref.slot(&*host, slot_usize) {
                    let clicked_id = stack.item().id(&*host);
                    let eff_catalog = rules::build_catalog(&menu.effective_config(&self.s.config));
                    if !rules::recipes_for_input(&eff_catalog, &clicked_id).is_empty() {
                        menu.selected_input = Some(clicked_id);
                        menu.page = 0;
                        needs_refresh = true;
                        game::play_sound(host, pos, rules::SOUND_SELECT_RECIPE, 0.8, 1.0);
                    }
                }
            }
        }

        if needs_refresh {
            let items = render_menu_items(&*host, &self.s, &mut menu, event.uuid);
            let _ = host.menu_set_items(event.uuid, event.window, items);
            game::lock(&self.s.open_menus).insert(event.uuid, (menu, pos));
        }
    }

    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        let mut guard = game::lock(&self.s.open_menus);
        if let Some((m, _)) = guard.get(&event.uuid) {
            if m.window == event.window {
                guard.remove(&event.uuid);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn block_declaration_matches_sawmill_spec() {
        let b = sawmill_block_decl();
        assert_eq!(b.id, "sawmill:sawmill");
        assert_eq!(b.template, "minecraft:stonecutter");
        assert_eq!(b.properties.hardness, Some(2.5));
        assert_eq!(b.properties.explosion_resistance, Some(2.5));
        assert_eq!(b.properties.map_color, Some(13));
        assert_eq!(b.properties.instrument, Some(NoteInstrument::Bass));
        assert_eq!(b.properties.sounds.as_deref(), Some("minecraft:oak_planks"));
        assert_eq!(b.properties.occludes, Some(false));
        assert!(b.state_properties.contains_key("bottom"));
        assert_eq!(b.default_state.get("bottom").map(String::as_str), Some("true"));
        assert_eq!(b.default_state.get("facing").map(String::as_str), Some("north"));
        assert_eq!(b.shapes.as_ref().unwrap().values.len(), 8);
        assert_eq!(b.collision_shapes.as_ref().unwrap().values.len(), 8);
    }

    #[test]
    fn profession_declaration_uses_sawmill_poi_and_trade_sets() {
        let p = carpenter_profession_decl();
        assert_eq!(p.key.0.to_string(), "sawmill:carpenter");
        assert_eq!(p.workstations.len(), 1);
        assert_eq!(p.workstations[0].block.to_string(), "sawmill:sawmill");
        assert_eq!(p.acquirable_poi[0].0.to_string(), "sawmill:carpenter");
        assert!(p.work_sound.is_none());
        assert_eq!(p.trades.len(), 5);
        for lvl in 1..=5u8 {
            assert_eq!(p.trades[(lvl - 1) as usize].0, lvl);
            assert_eq!(
                p.trades[(lvl - 1) as usize].1.0.to_string(),
                format!("sawmill:carpenter/level_{lvl}")
            );
        }
    }

    #[test]
    fn commands_use_valid_typed_arguments_and_no_shadowing() {
        for usage in COMMANDS {
            assert!(
                !usage.contains("<count:int>")
                    && !usage.contains("<item:word>")
                    && !usage.contains(":greedy>"),
                "invalid arg syntax in {usage}"
            );
        }
        assert!(COMMANDS.iter().any(|c| c.contains("<item:id>")));
        assert!(COMMANDS.iter().any(|c| c.contains("<count:integer>")));
        // Ensure no bare literal-only command shadows a same-prefix parameterized command
        let mut bare_prefixes = std::collections::BTreeSet::new();
        for usage in COMMANDS {
            if !usage.contains('<') {
                bare_prefixes.insert(usage.split_whitespace().collect::<Vec<_>>());
            }
        }
        for usage in COMMANDS {
            if usage.contains('<') {
                let lits: Vec<&str> = usage
                    .split_whitespace()
                    .take_while(|tok| !tok.starts_with('<'))
                    .collect();
                assert!(
                    !bare_prefixes.contains(&lits),
                    "literal-only command shadows parameterized command: {usage}"
                );
            }
        }
    }

    #[test]
    fn registers_and_runs_commands_on_fake_host() {
        let mod_inst = Sawmill::default();
        let entries = vec![ModEntry::new("sawmill", Box::new(Sawmill::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let src = CommandSource::Console {
                permission: PermissionLevel::All,
            };
            let dim = DimensionKey::OVERWORLD;
            let invoke = |lits: &[&str], args: Vec<CommandArgument>| {
                CommandInvocation::new(
                    lits.iter().map(|s| (*s).to_string()).collect(),
                    args,
                    dim.clone(),
                    [0.0, 64.0, 0.0],
                )
            };

            let stats = run_command(&mod_inst.s, &mut host, &src, &invoke(&["sawmill", "stats"], vec![]))
                .flatten()
                .expect("stats output");
            assert!(stats.contains("12 wood families"));
            assert!(stats.contains("12 base carpenter trades"));

            let cfg = run_command(&mod_inst.s, &mut host, &src, &invoke(&["sawmill", "config"], vec![]))
                .flatten()
                .expect("config output");
            assert!(cfg.contains("max_discount=0.35"));
            assert!(cfg.contains("planks_only_one=true"));

            let recipes = run_command(
                &mod_inst.s,
                &mut host,
                &src,
                &invoke(
                    &["sawmill", "recipes"],
                    vec![CommandArgument::new(
                        "item".to_string(),
                        CommandArgumentValue::Id(Identifier::parse("minecraft:oak_log").unwrap()),
                    )],
                ),
            )
            .flatten()
            .expect("recipes output");
            assert!(recipes.contains("minecraft:oak_planks"));
            assert!(recipes.contains("minecraft:oak_stairs"));

            let no_recipes = run_command(
                &mod_inst.s,
                &mut host,
                &src,
                &invoke(
                    &["sawmill", "recipes"],
                    vec![CommandArgument::new(
                        "item".to_string(),
                        CommandArgumentValue::Id(Identifier::parse("minecraft:stone").unwrap()),
                    )],
                ),
            )
            .flatten()
            .expect("empty recipes output");
            assert!(no_recipes.contains("No woodcutting recipes"));

            let cut_preview = run_command(
                &mod_inst.s,
                &mut host,
                &src,
                &invoke(
                    &["sawmill", "cut"],
                    vec![
                        CommandArgument::new(
                            "item".to_string(),
                            CommandArgumentValue::Id(
                                Identifier::parse("minecraft:oak_log").unwrap(),
                            ),
                        ),
                        CommandArgument::new(
                            "output".to_string(),
                            CommandArgumentValue::Id(
                                Identifier::parse("minecraft:oak_planks").unwrap(),
                            ),
                        ),
                        CommandArgument::new(
                            "count".to_string(),
                            CommandArgumentValue::Integer(3),
                        ),
                    ],
                ),
            )
            .flatten()
            .expect("cut preview");
            assert!(cut_preview.contains("3x minecraft:oak_log -> 12x minecraft:oak_planks"));

            let cut_string_arg = run_command(
                &mod_inst.s,
                &mut host,
                &src,
                &invoke(
                    &["sawmill", "cut"],
                    vec![
                        CommandArgument::new(
                            "item".to_string(),
                            CommandArgumentValue::String("minecraft:oak_log".to_string()),
                        ),
                        CommandArgument::new(
                            "output".to_string(),
                            CommandArgumentValue::String("minecraft:oak_slab".to_string()),
                        ),
                    ],
                ),
            )
            .flatten()
            .expect("cut string arg preview");
            assert!(cut_string_arg.contains("1x minecraft:oak_log -> 8x minecraft:oak_slab"));

            let cut_bad = run_command(
                &mod_inst.s,
                &mut host,
                &src,
                &invoke(
                    &["sawmill", "cut"],
                    vec![
                        CommandArgument::new(
                            "item".to_string(),
                            CommandArgumentValue::Id(
                                Identifier::parse("minecraft:oak_log").unwrap(),
                            ),
                        ),
                        CommandArgument::new(
                            "output".to_string(),
                            CommandArgumentValue::Id(
                                Identifier::parse("minecraft:stone").unwrap(),
                            ),
                        ),
                    ],
                ),
            )
            .flatten()
            .expect("cut error");
            assert!(cut_bad.contains("No sawmill recipe"));

            let open_console = run_command(&mod_inst.s, &mut host, &src, &invoke(&["sawmill", "open"], vec![]))
                .flatten()
                .expect("open console");
            assert!(open_console.contains("Must be run by a player"));

            let help = run_command(&mod_inst.s, &mut host, &src, &invoke(&["sawmill", "help"], vec![]))
                .flatten()
                .expect("help");
            assert!(help.contains("Commands: /sawmill"));

            let trades = run_command(&mod_inst.s, &mut host, &src, &invoke(&["sawmill", "trades"], vec![]))
                .flatten()
                .expect("trades output");
            assert!(trades.contains("minecraft:emerald"));
            assert!(!trades.contains("emerald_block"));
            assert!(trades.contains("minecraft:armor_stand"));
            assert!(trades.contains("minecraft:piston"));
            assert!(trades.contains("L3: 1x minecraft:emerald + 4x log (biome) -> 4x stripped_log (biome)"));

            assert!(run_command(&mod_inst.s, &mut host, &src, &invoke(&["say"], vec![])).is_none());
        });
    }

    #[test]
    fn menu_lifecycle_ignores_bad_clicks_and_clears_open_windows() {
        let state = Sawmill::default();
        let uuid = 42u128;
        let menu = SawmillMenuState::new(7, Some("minecraft:oak_log".to_string()), &state.s.config);
        game::lock(&state.s.open_menus).insert(uuid, (menu, [0, 64, 0]));
        assert!(game::lock(&state.s.open_menus).contains_key(&uuid));

        let mut host = FakeHost::new();
        // Negative slot and mismatched window IDs return early without touching host registries.
        let mut neg = MenuClickedEvent {
            uuid,
            window: 7,
            slot: -1,
            button: 0,
            mode: 0,
        };
        state.menu_clicked(&mut host, &mut neg);
        let mut wrong_win = MenuClickedEvent {
            uuid,
            window: 99,
            slot: SawmillMenuState::SLOT_CRAFT_MODE as i32,
            button: 0,
            mode: 0,
        };
        state.menu_clicked(&mut host, &mut wrong_win);
        let mut wrong_player = MenuClickedEvent {
            uuid: 999,
            window: 7,
            slot: SawmillMenuState::SLOT_TOGGLE_PLANKS_ONE as i32,
            button: 0,
            mode: 0,
        };
        state.menu_clicked(&mut host, &mut wrong_player);
        assert!(!game::lock(&state.s.open_menus).get(&uuid).unwrap().0.craft_max);
        assert!(
            game::lock(&state.s.open_menus)
                .get(&uuid)
                .unwrap()
                .0
                .planks_only_one
        );

        // Mismatched window on close must not drop the live window.
        let mut wrong_close = MenuClosedEvent { uuid, window: 99 };
        state.menu_closed(&mut host, &mut wrong_close);
        assert!(game::lock(&state.s.open_menus).contains_key(&uuid));

        let mut closed = MenuClosedEvent { uuid, window: 7 };
        state.menu_closed(&mut host, &mut closed);
        assert!(!game::lock(&state.s.open_menus).contains_key(&uuid));
    }

    #[test]
    fn hooks_register_commands_and_block_decl_count_is_one() {
        let mod_inst = Sawmill::default();
        let decls = [sawmill_block_decl()];
        assert_eq!(decls.len(), 1);
        assert_eq!(decls[0].id, "sawmill:sawmill");

        let mut host = FakeHost::new();
        let mut commands = Vec::new();
        mod_inst.register_commands(
            &mut host,
            &mut RegisterCommandsEvent {
                commands: &mut commands,
            },
        );
        assert_eq!(commands.len(), COMMANDS.len());
    }
}
