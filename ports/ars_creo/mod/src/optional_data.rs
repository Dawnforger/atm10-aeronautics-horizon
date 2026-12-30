//! Cross-mod gated data pack entries emitted by `tools/build_content.py`.
//!
//! Injected via `Hooks::data_pack_files` only when both `ars_nouveau` and `create` are loaded.

pub const STARBUNCLE_WHEEL_RECIPE_KEY: &str = "recipe/ars_creo:starbuncle_wheel";
pub const STARBUNCLE_WHEEL_RECIPE: &[u8] = r##"{
  "type": "minecraft:crafting_shapeless",
  "ingredients": [
    "ars_nouveau:starbuncle_charm",
    "create:water_wheel"
  ],
  "result": {
    "id": "ars_creo:starbuncle_wheel",
    "count": 1
  }
}
"##.as_bytes();
