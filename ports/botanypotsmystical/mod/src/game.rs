//! Thin helpers bridging `rules` + `data_catalog` and Horizon host traits.

use crate::{data_catalog, rules};
use mod_api::*;

/// Send a plain command feedback line to the executing source (honours silence & track-output).
pub fn feedback(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(line.into()));
}

/// Send a command failure line to the executing source.
pub fn failure(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().failure(Text::literal(line.into()));
}

/// Collect the dynamic data-pack overlays contributed via `Hooks::data_pack_files`.
///
/// Always supplies `tags/botanypots:item/soil/dirt` so Mystical Agriculture farmlands join
/// BotanyPots' dirt soil tag without declaring ownership of the `botanypots` namespace
/// (which would clash with `botanypots` under Horizon's namespace collision fence).
/// When `mystical_agriculture_loaded` is `false`, every farmland entry is marked optional
/// (`"required": false`) so Horizon's tag loader does not emit missing-reference errors
/// while `mysticalagriculture` is unported. When `include_soil_recipes` is `true`, also
/// supplies the 12 `botanypots:block_derived_soil` recipes for MA farmlands and cruxes.
pub fn build_data_pack_overlays_for(
    include_soil_recipes: bool,
    mystical_agriculture_loaded: bool,
) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();

    let tag_entries: Vec<(&str, bool)> = data_catalog::DIRT_SOIL_TAG_ENTRIES
        .iter()
        .map(|e| (e.id, e.required && mystical_agriculture_loaded))
        .collect();
    let tag_json = rules::build_dirt_tag_json(&tag_entries);
    files.push(("tags/botanypots:item/soil/dirt".to_owned(), tag_json.into_bytes()));

    if include_soil_recipes {
        for soil in data_catalog::JAR_SOILS {
            let key = format!("recipe/botanypots:{}", soil.recipe_path);
            let json = rules::generate_soil_recipe_json(soil.block_id, soil.growth_modifier);
            files.push((key, json.into_bytes()));
        }
    }

    files
}

/// Collect overlays assuming `mysticalagriculture` is loaded (exact upstream `required` flags).
#[allow(dead_code)] // Kept for compatibility with callers/tests exercising full upstream tag flags.
pub fn build_data_pack_overlays(include_soil_recipes: bool) -> Vec<(String, Vec<u8>)> {
    build_data_pack_overlays_for(include_soil_recipes, true)
}

/// Look up a `JarCropEntry` by `crop_id` (case-sensitive exact match).
pub fn find_jar_crop(crop_id: &str) -> Option<&'static data_catalog::JarCropEntry> {
    data_catalog::JAR_CROPS.iter().find(|c| c.crop_id == crop_id)
}

/// Format a resolved crop into concise human-readable command output lines.
pub fn format_resolved_crop(resolved: &rules::ResolvedMysticalCrop) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push(format!(
        "Crop {} (seed: {}, block: {})",
        resolved.crop_id, resolved.seed_item_id, resolved.crop_block_id
    ));
    lines.push(format!(
        "  soil: {} | growth_ticks: {} ({:.1}s) | light: {} | mods: {:.2}x/{:.2}x",
        resolved.soil.display(),
        resolved.growth_ticks,
        f64::from(resolved.growth_ticks) / 20.0,
        resolved.light_level,
        resolved.growth_modifier,
        resolved.yield_modifier,
    ));
    for drop in &resolved.drops {
        lines.push(format!(
            "  drop: {}x {} ({:.1}%)",
            drop.count,
            drop.item_id,
            drop.chance * 100.0
        ));
    }
    lines
}
