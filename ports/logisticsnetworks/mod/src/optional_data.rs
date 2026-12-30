//! Optional cross-mod crafting recipes normalized for Horizon 26.4.1.
//!
//! These recipes depend on items from optional mods (`ae2`, `refinedstorage`,
//! `ars_nouveau`, `mekanism`) and are injected via `Hooks::data_pack_files` only
//! when the corresponding mod is loaded, so standalone Horizon logs zero
//! `invalid data file` or `recipes: invalid ingredient` warnings.

/// `(pack_key, json_body)` for the Applied Energistics 2 `network_upgrade` recipe.
pub const AE2_RECIPES: &[(&str, &str)] = &[(
    "recipe/logisticsnetworks:network_upgrade_ae2",
    r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["KCK","SIS","KCK"],"key":{"K":"minecraft:clay","C":["#ae2:glass_cable","#ae2:covered_cable","#ae2:smart_cable","#ae2:covered_dense_cable","#ae2:smart_dense_cable"],"S":"ae2:speed_card","I":"#ae2:interface"},"result":{"id":"logisticsnetworks:network_upgrade","count":1}}"##,
)];

/// `(pack_key, json_body)` for the Refined Storage `network_upgrade` recipe.
pub const REFINEDSTORAGE_RECIPES: &[(&str, &str)] = &[(
    "recipe/logisticsnetworks:network_upgrade_refinedstorage",
    r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["KCK","SIS","KCK"],"key":{"K":"minecraft:clay","C":"#refinedstorage:cables","S":"refinedstorage:speed_upgrade","I":"refinedstorage:interface"},"result":{"id":"logisticsnetworks:network_upgrade","count":1}}"##,
)];

/// `(pack_key, json_body)` for the Ars Nouveau `ars_source_upgrade` recipe.
pub const ARS_NOUVEAU_RECIPES: &[(&str, &str)] = &[(
    "recipe/logisticsnetworks:ars_source_upgrade",
    r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["GSG","CSC","GSG"],"key":{"G":"ars_nouveau:source_gem","S":"ars_nouveau:source_jar","C":"logisticsnetworks:iron_upgrade"},"result":{"id":"logisticsnetworks:ars_source_upgrade","count":1}}"##,
)];

/// `(pack_key, json_body)` for the Mekanism `mekanism_chemical_upgrade` recipe.
pub const MEKANISM_RECIPES: &[(&str, &str)] = &[(
    "recipe/logisticsnetworks:mekanism_chemical_upgrade",
    r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["GTG","CSC","GTG"],"key":{"G":"mekanism:basic_chemical_tank","T":"mekanism:alloy_infused","C":"minecraft:chest","S":"logisticsnetworks:iron_upgrade"},"result":{"id":"logisticsnetworks:mekanism_chemical_upgrade","count":1}}"##,
)];
