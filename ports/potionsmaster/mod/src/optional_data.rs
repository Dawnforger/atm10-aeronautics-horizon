//! Dynamic data pack files injected via `Hooks::data_pack_files` (Horizon API 106).
//!
//! Two things live here instead of static `mod/data/potionsmaster/recipe/*.json`:
//! 1. All 66 `minecraft:brewing` recipes (base + splash + lingering for each of the 22 ores),
//!    emitted under `recipe/minecraft:brewing/potionsmaster_*` because Horizon's `Brewing::load`
//!    only reads overlay entries whose id starts with `minecraft:brewing/`, and the generic
//!    mod recipe validator rejects `reagent` objects in `data/<mod>/recipe/`.
//! 2. Cross-mod ATM10A ore powder crafting recipes (12 ores owned by `allthemodium` or
//!    `alltheores`), emitted only when the owning mod is actually loaded so standalone worlds
//!    never emit unresolved `#c:ores/*` ingredient warnings.

use crate::rules;

/// Builds all dynamic data pack recipe files for the active server mod set.
pub fn build_data_pack_files(loaded_mods: &[String]) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::with_capacity(rules::ORES.len() * rules::BREW_TIERS.len() + 12);

    // Always emit all 66 OreSight brewing recipes (mundane -> base -> splash -> lingering).
    for spec in rules::ORES {
        for &tier in rules::BREW_TIERS {
            files.push((
                rules::brewing_recipe_key(spec, tier),
                rules::brewing_recipe_json(spec, tier).into_bytes(),
            ));
        }
    }

    // Conditionally emit the 12 cross-mod powder crafting recipes when their mod is present.
    for spec in rules::ORES {
        if rules::is_vanilla_ore_recipe(spec) {
            continue;
        }
        let Some(owner_mod) = rules::item_namespace(spec.recipe_item) else {
            continue;
        };
        if loaded_mods.iter().any(|m| m == owner_mod) {
            files.push((
                rules::optional_powder_recipe_key(spec),
                rules::optional_powder_recipe_json(spec).into_bytes(),
            ));
        }
    }

    files
}
