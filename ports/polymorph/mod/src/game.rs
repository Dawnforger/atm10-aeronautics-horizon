//! Thin helpers bridging pure `rules` and Horizon 26.4.1 host traits.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use mod_api::*;

use crate::rules::{
    self, IngredientSpec, MenuKind, RecipeCategory, RecipePair, RecipeSpec, StackKey,
    WidgetLayout, ITEM_ICON_SIZE, OUTPUT_SIZE, SELECTOR_SIZE,
};

/// File name under the save's `horizon-mod-data/polymorph/` directory.
pub const BLOCK_CHOICES_FILE: &str = "block_choices.tsv";
/// Conflict report file name under `horizon-mod-data/polymorph/` and `logs/`.
pub const CONFLICTS_FILE: &str = "conflicts.log";

/// Build a cached `ItemKey -> item_id` lookup map for use inside `crafting_recipe_choice`,
/// which only receives `&dyn LoopContext` (no `&dyn Host`).
pub fn build_item_key_map(host: &dyn Host) -> HashMap<ItemKey, String> {
    let mut map = HashMap::new();
    for ident in host.item_ids() {
        if let Some(key) = host.item_key(&ident) {
            map.insert(key, ident.to_string());
        }
    }
    map
}

/// Format a deterministic canonical component summary for an `ItemStack`.
///
/// Includes `damage_component()` plus the sorted `BTreeMap`-backed component patch so outputs
/// that differ only by enchantments, potions, custom names, or trims remain distinct in sorting,
/// deduplication, and crafting signatures.
pub fn format_stack_components(stack: &ItemStack) -> String {
    let mut parts = Vec::new();
    if let Some(dmg) = stack.damage_component() {
        parts.push(format!("dmg={dmg}"));
    }
    if let Some(comp) = stack.components() {
        let nbt = comp.as_nbt();
        if !nbt.is_empty() {
            parts.push(format!("cmp={nbt:?}"));
        }
    }
    parts.join(";")
}

/// Convert a Horizon `ItemStack` to a pure `StackKey` using a pre-built `ItemKey -> String` map.
/// Safe to call inside `crafting_recipe_choice` where only `&dyn LoopContext` is available.
pub fn stack_key_cached(stack: &ItemStack, item_names: &HashMap<ItemKey, String>) -> StackKey {
    let id = item_names
        .get(&stack.item())
        .cloned()
        .unwrap_or_else(|| format!("{:?}", stack.item()));
    StackKey::new(id, stack.count(), format_stack_components(stack))
}

/// Convert a Horizon `ItemStack` to a pure `StackKey` via `&dyn Host`.
pub fn stack_key_with_host(host: &dyn Host, stack: &ItemStack) -> StackKey {
    let id = stack.item().id(host);
    StackKey::new(id, stack.count(), format_stack_components(stack))
}

/// Convert a Horizon `Ingredient` into a pure `IngredientSpec`.
pub fn ingredient_spec(host: &dyn Host, ing: &Ingredient) -> IngredientSpec {
    match ing.item_keys(host) {
        Ok(keys) => {
            let mut items = BTreeSet::new();
            for k in keys.iter() {
                items.insert(k.id(host));
            }
            IngredientSpec { items }
        }
        Err(_) => IngredientSpec::empty(),
    }
}

/// Detect `(is_shaped, width, height)` from a recipe's raw JSON value.
fn shaped_dimensions(recipe: &Recipe) -> (bool, u32, u32) {
    let Some(obj) = recipe.json.as_object() else {
        return (false, 0, 0);
    };
    let rtype = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if rtype != "minecraft:crafting_shaped" && rtype != "crafting_shaped" {
        return (false, 0, 0);
    }
    let Some(pattern) = obj.get("pattern").and_then(|v| v.as_array()) else {
        return (true, 0, 0);
    };
    let height = pattern.len() as u32;
    let width = pattern
        .iter()
        .filter_map(|row| row.as_str().map(|s| s.chars().count() as u32))
        .max()
        .unwrap_or(0);
    (true, width, height)
}

/// True when a recipe is a special/dynamic crafting recipe (matches Java `CustomRecipe`).
fn is_special_recipe(recipe: &Recipe) -> bool {
    if let Some(rtype) = recipe
        .json
        .as_object()
        .and_then(|o| o.get("type"))
        .and_then(|v| v.as_str())
    {
        if rtype.starts_with("minecraft:crafting_special_")
            || rtype.starts_with("crafting_special_")
            || rtype.ends_with("crafting_decorated_pot")
        {
            return true;
        }
    }
    matches!(
        recipe.rule,
        Some(
            RecipeRule::BannerDuplicate { .. }
                | RecipeRule::ShieldDecoration { .. }
                | RecipeRule::Dye { .. }
                | RecipeRule::Transmute { .. }
        )
    )
}

/// Convert a Horizon `Recipe` into a pure `RecipeSpec` for `/polymorph conflicts`.
pub fn recipe_to_spec(host: &dyn Host, category: RecipeCategory, recipe: &Recipe) -> RecipeSpec {
    if category == RecipeCategory::Smithing {
        return match &recipe.rule {
            Some(RecipeRule::SmithingTransform {
                template,
                base,
                addition,
                ..
            }) => RecipeSpec::smithing(
                recipe.id.clone(),
                template
                    .as_ref()
                    .map(|i| ingredient_spec(host, i))
                    .unwrap_or_else(IngredientSpec::empty),
                ingredient_spec(host, base),
                addition
                    .as_ref()
                    .map(|i| ingredient_spec(host, i))
                    .unwrap_or_else(IngredientSpec::empty),
            ),
            Some(RecipeRule::SmithingTrim {
                template,
                base,
                addition,
                ..
            }) => RecipeSpec::smithing(
                recipe.id.clone(),
                ingredient_spec(host, template),
                ingredient_spec(host, base),
                ingredient_spec(host, addition),
            ),
            _ => RecipeSpec::special(recipe.id.clone(), category),
        };
    }

    if is_special_recipe(recipe) {
        return RecipeSpec::special(recipe.id.clone(), category);
    }

    let specs: Vec<IngredientSpec> = recipe
        .ingredients
        .iter()
        .map(|i| ingredient_spec(host, i))
        .collect();
    if category == RecipeCategory::Crafting {
        let (shaped, w, h) = shaped_dimensions(recipe);
        if shaped {
            return RecipeSpec::shaped(recipe.id.clone(), w, h, specs);
        }
    }
    RecipeSpec::shapeless(recipe.id.clone(), category, specs)
}

/// Scan all recipes loaded on `host` across the 5 upstream Polymorph categories.
pub fn scan_host_conflicts(host: &dyn Host) -> rules::ConflictReport {
    let mut all_specs = Vec::new();
    for cat in RecipeCategory::ALL {
        let recipes = host.recipes_of_type(cat.id());
        for r in recipes.iter() {
            all_specs.push(recipe_to_spec(host, cat, r));
        }
    }
    rules::scan_all_conflicts(&all_specs)
}

/// Write conflict report to the world's `horizon-mod-data/polymorph/conflicts.log`
/// and also best-effort to `<game_dir>/logs/conflicts.log` (matching upstream path).
pub fn write_conflict_report(host: &dyn ServerHost, formatted: &str) -> Option<String> {
    let mut saved_at = None;
    if let Ok(path) = ConfigPath::new(CONFLICTS_FILE) {
        if host
            .world_data_files()
            .write(&path, formatted.as_bytes())
            .is_ok()
        {
            saved_at = Some(format!("horizon-mod-data/polymorph/{CONFLICTS_FILE}"));
        }
    }
    let log_file: PathBuf = host.log_file();
    if let Some(logs_dir) = log_file.parent() {
        let target = logs_dir.join(CONFLICTS_FILE);
        if std::fs::write(&target, formatted.as_bytes()).is_ok() {
            saved_at = Some("logs/conflicts.log".to_string());
        }
    }
    saved_at
}

/// Load persistent block-entity choices from the current save.
pub fn load_block_choices(host: &dyn ServerHost, store: &mut rules::SelectionStore) {
    let Ok(path) = ConfigPath::new(BLOCK_CHOICES_FILE) else {
        return;
    };
    if let Ok(bytes) = host.world_data_files().read(&path) {
        store.decode_block_choices(&bytes);
    }
}

/// Persist block-entity choices to the current save if dirty.
pub fn save_block_choices(host: &dyn ServerHost, store: &mut rules::SelectionStore) {
    if !store.block_choices_dirty {
        return;
    }
    let Ok(path) = ConfigPath::new(BLOCK_CHOICES_FILE) else {
        return;
    };
    let bytes = store.encode_block_choices();
    if host.world_data_files().write(&path, &bytes).is_ok() {
        store.block_choices_dirty = false;
    }
}

/// Find the result slot box `[x, y, w, h]` for a supported menu on the client.
pub fn menu_result_box(host: &dyn ClientHost, menu: MenuRef, kind: MenuKind) -> Option<[f32; 4]> {
    let boxes = menu.slot_boxes(host)?;
    let kinds = menu.slot_kinds(host)?;
    if let Some(idx) = kinds.iter().position(|k| *k == MenuSlotKind::Result) {
        if let Some(Some(b)) = boxes.get(idx) {
            return Some(*b);
        }
    }
    let fallback_idx = match kind {
        MenuKind::Inventory | MenuKind::CraftingTable => 0,
        MenuKind::Furnace | MenuKind::BlastFurnace | MenuKind::Smoker => 2,
        MenuKind::Smithing => 3,
        MenuKind::Crafter => 9,
    };
    boxes.get(fallback_idx).and_then(|b| *b)
}

/// Compute matching conflicting recipes for a cooking/smithing menu from client-side recipes.
pub fn client_matching_pairs(
    host: &dyn ClientHost,
    menu: MenuRef,
    kind: MenuKind,
) -> (String, Vec<RecipePair>) {
    let recipes = host.recipes_of_type(kind.recipe_type());
    if recipes.is_empty() {
        return (String::new(), Vec::new());
    }

    match kind {
        MenuKind::Furnace | MenuKind::BlastFurnace | MenuKind::Smoker => {
            let Some(Some(input)) = menu.slot(host, 0) else {
                return (String::new(), Vec::new());
            };
            let mut pairs = Vec::new();
            for r in recipes.iter() {
                if let (Some(ing), Some(out)) = (r.ingredients.first(), r.results.first()) {
                    if ing.test(host, &input) {
                        pairs.push(RecipePair::new(
                            r.id.clone(),
                            stack_key_with_host(host, out),
                        ));
                    }
                }
            }
            let pairs = rules::sort_and_dedup_pairs(pairs);
            let sig = rules::recipe_set_signature(
                &pairs.iter().map(|p| p.recipe_id.clone()).collect::<Vec<_>>(),
            );
            (sig, pairs)
        }
        MenuKind::Smithing => {
            let tmpl = menu.slot(host, 0).flatten();
            let base = menu.slot(host, 1).flatten();
            let add = menu.slot(host, 2).flatten();
            let Some(base_stack) = base.as_ref() else {
                return (String::new(), Vec::new());
            };
            let mut pairs = Vec::new();
            for r in recipes.iter() {
                let matched = match &r.rule {
                    Some(RecipeRule::SmithingTransform {
                        template,
                        base: b_ing,
                        addition,
                        result,
                    }) => {
                        let t_ok = match (template, &tmpl) {
                            (Some(i), Some(s)) => i.test(host, s),
                            (None, None) => true,
                            _ => false,
                        };
                        let b_ok = b_ing.test(host, base_stack);
                        let a_ok = match (addition, &add) {
                            (Some(i), Some(s)) => i.test(host, s),
                            (None, None) => true,
                            _ => false,
                        };
                        if t_ok && b_ok && a_ok {
                            let item_id = result
                                .item
                                .clone()
                                .unwrap_or_else(|| base_stack.item().id(host));
                            Some(StackKey::new(
                                item_id,
                                result.count.max(1),
                                format_stack_components(base_stack),
                            ))
                        } else {
                            None
                        }
                    }
                    Some(RecipeRule::SmithingTrim {
                        template,
                        base: b_ing,
                        addition,
                        ..
                    }) => {
                        let (Some(t_s), Some(a_s)) = (&tmpl, &add) else {
                            continue;
                        };
                        if template.test(host, t_s)
                            && b_ing.test(host, base_stack)
                            && addition.test(host, a_s)
                        {
                            Some(stack_key_with_host(host, base_stack))
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if let Some(out_key) = matched {
                    pairs.push(RecipePair::new(r.id.clone(), out_key));
                }
            }
            let pairs = rules::sort_and_dedup_pairs(pairs);
            let sig = rules::smithing_signature(
                tmpl.as_ref().map(|s| stack_key_with_host(host, s)).as_ref(),
                Some(&stack_key_with_host(host, base_stack)),
                add.as_ref().map(|s| stack_key_with_host(host, s)).as_ref(),
            );
            (sig, pairs)
        }
        MenuKind::Inventory | MenuKind::CraftingTable | MenuKind::Crafter => {
            (String::new(), Vec::new())
        }
    }
}

/// Copy base item damage/components and apply a `RecipeTemplate` patch onto `target`.
pub fn apply_smithing_template_components(
    target: &mut ItemStack,
    base_stack: &ItemStack,
    result_components: Option<&Tag>,
) {
    if let Some(dmg) = base_stack.damage_component() {
        target.set_damage(dmg);
    }
    if let Some(base_comp) = base_stack.components() {
        let _ = target.apply_components(base_comp.as_nbt());
    }
    if let Some(Tag::Compound(patch)) = result_components {
        let _ = target.apply_components(patch);
    }
}

/// Find matching smithing transform recipe outputs on the server, preserving base item
/// components/enchantments and sorting deterministically to match client display order.
pub fn server_matching_smithing(
    host: &dyn ServerHost,
    inputs: &[Option<ItemStack>],
) -> Vec<(String, ItemStack)> {
    let tmpl = inputs.first().and_then(|o| o.as_ref());
    let base = inputs.get(1).and_then(|o| o.as_ref());
    let add = inputs.get(2).and_then(|o| o.as_ref());
    let Some(base_stack) = base else {
        return Vec::new();
    };

    let recipes = host.recipes_of_type("minecraft:smithing");
    let mut matches: Vec<(RecipePair, ItemStack)> = Vec::new();
    for r in recipes.iter() {
        if let Some(RecipeRule::SmithingTransform {
            template,
            base: b_ing,
            addition,
            result,
        }) = &r.rule
        {
            let t_ok = match (template, tmpl) {
                (Some(i), Some(s)) => i.test(host, s),
                (None, None) => true,
                _ => false,
            };
            let b_ok = b_ing.test(host, base_stack);
            let a_ok = match (addition, add) {
                (Some(i), Some(s)) => i.test(host, s),
                (None, None) => true,
                _ => false,
            };
            if t_ok && b_ok && a_ok {
                let target_key = result
                    .item
                    .as_deref()
                    .and_then(|id| Identifier::parse(id).ok())
                    .and_then(|ident| host.item_key(&ident))
                    .unwrap_or_else(|| base_stack.item());
                if let Some(mut replaced) = ItemStack::new(target_key, result.count.max(1)) {
                    apply_smithing_template_components(
                        &mut replaced,
                        base_stack,
                        result.components.as_ref(),
                    );
                    let pair = RecipePair::new(r.id.clone(), stack_key_with_host(host, &replaced));
                    matches.push((pair, replaced));
                }
            }
        }
    }
    matches.sort_by(|(a, _), (b, _)| a.cmp_upstream(b).then_with(|| a.recipe_id.cmp(&b.recipe_id)));
    matches.into_iter().map(|(p, s)| (p.recipe_id, s)).collect()
}

/// Draw Polymorph's selector button and (when expanded) output button strip.
pub fn draw_polymorph_overlay(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    layout: &WidgetLayout,
    pairs: &[RecipePair],
    selected: Option<&str>,
    open: bool,
    mouse: [f32; 2],
) {
    let sel_hovered = layout.hit_selector(mouse[0], mouse[1]);
    let sel_sprite = if sel_hovered {
        "polymorph:selector_button_highlighted"
    } else {
        "polymorph:selector_button"
    };
    let sel_src = [0.0, 0.0, SELECTOR_SIZE as f32, SELECTOR_SIZE as f32];
    if !draw.sprite(sel_sprite, sel_src, layout.selector_rect, None) {
        let bg = if sel_hovered { 0xEE4A7A4A } else { 0xDD383838 };
        draw.fill(layout.selector_rect, bg);
        draw.fill(
            [
                layout.selector_rect[0] + 1.0,
                layout.selector_rect[1] + 1.0,
                layout.selector_rect[2] - 2.0,
                layout.selector_rect[3] - 2.0,
            ],
            if sel_hovered { 0xFF6AB06A } else { 0xFF606060 },
        );
        draw.text(
            "<>",
            [layout.selector_rect[0] + 2.0, layout.selector_rect[1] + 4.0],
            0xFFFFFFFF,
            true,
        );
    }

    if !open {
        return;
    }

    let out_src = [0.0, 0.0, OUTPUT_SIZE as f32, OUTPUT_SIZE as f32];
    let mut hovered_pair: Option<&RecipePair> = None;

    for (pair, &rect) in pairs.iter().zip(layout.output_rects.iter()) {
        let hovered = WidgetLayout::point_in_rect(mouse[0], mouse[1], rect);
        if hovered {
            hovered_pair = Some(pair);
        }
        let is_selected = selected == Some(pair.recipe_id.as_str());
        let sprite = match (is_selected, hovered) {
            (true, true) => "polymorph:current_output_highlighted",
            (true, false) => "polymorph:current_output",
            (false, true) => "polymorph:output_button_highlighted",
            (false, false) => "polymorph:output_button",
        };
        if !draw.sprite(sprite, out_src, rect, None) {
            let border = match (is_selected, hovered) {
                (true, _) => 0xFF45D155,
                (false, true) => 0xFFFFFFFF,
                (false, false) => 0xFF505050,
            };
            draw.fill(rect, border);
            draw.fill(
                [rect[0] + 2.0, rect[1] + 2.0, rect[2] - 4.0, rect[3] - 4.0],
                0xEE2B2B2B,
            );
        }

        if let Ok(ident) = Identifier::parse(&pair.output.item) {
            if let Some(item_key) = host.item_key(&ident) {
                let icon_pos = [rect[0] + 4.0, rect[1] + 4.0];
                if let Some(stack) = ItemStack::new(item_key, pair.output.count.max(1)) {
                    let _ = draw.item_stack(&stack, icon_pos, ITEM_ICON_SIZE as f32);
                } else {
                    let _ = draw.item(item_key, icon_pos, ITEM_ICON_SIZE as f32);
                }
                if pair.output.count > 1 {
                    let count_str = pair.output.count.to_string();
                    let w = draw.text_width(&count_str);
                    draw.text(
                        &count_str,
                        [rect[0] + 21.0 - w, rect[1] + 13.0],
                        0xFFFFFFFF,
                        true,
                    );
                }
            }
        }
    }

    if let Some(pair) = hovered_pair {
        let lines = [
            Text::literal(pair.output.item.clone()),
            Text::literal(pair.recipe_id.clone()),
        ];
        let _ = draw.gui_tooltip(&lines, mouse);
    }
}
