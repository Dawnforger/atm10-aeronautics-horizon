//! Cross-mod gated data pack entries (inline, never `include_bytes!`).
//!
//! Upstream AllTheTweaks ships `data/mekanism/…` and `data/silentgear/…` files guarded by
//! `neoforge:mod_loaded`. They are injected via `Hooks::data_pack_files` only when the target
//! mod is present, so a standalone Horizon run logs zero unknown-serializer / invalid-ingredient
//! warnings and never declares a foreign namespace in `horizon-mod.toml`.

/// Mod id gating [`MEKANISM_CRUSHING_KEY`].
pub const MEKANISM_MOD: &str = "mekanism";
/// Mod id gating [`SILENTGEAR_TIER5_KEY`].
pub const SILENTGEAR_MOD: &str = "silentgear";

/// Overlay key of the ATM Star -> 5x ATM Star Shard Mekanism crusher recipe.
pub const MEKANISM_CRUSHING_KEY: &str = "recipe/mekanism:atmstarshard/atm_star_shard";
/// Upstream `data/mekanism/recipe/atmstarshard/atm_star_shard.json` (conditions dropped: gated in Rust).
pub const MEKANISM_CRUSHING: &[u8] = r##"{
  "type": "mekanism:crushing",
  "input": {
    "count": 1,
    "item": "allthetweaks:atm_star"
  },
  "output": {
    "id": "allthetweaks:atm_star_shard",
    "count": 5
  }
}
"##
.as_bytes();

/// Overlay key of the Silent Gear tier-5 grader catalyst item tag.
pub const SILENTGEAR_TIER5_KEY: &str = "tags/silentgear:item/grader_catalysts/tier5";
/// Upstream `data/silentgear/tags/items/grader_catalysts/tier5.json`.
pub const SILENTGEAR_TIER5: &[u8] = r##"{
  "values": [
    "allthetweaks:allthecatalystium"
  ]
}
"##
.as_bytes();

/// Files to contribute for the given loaded-mod flags.
pub fn files_for(mekanism: bool, silentgear: bool) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    if mekanism {
        out.push((MEKANISM_CRUSHING_KEY.to_owned(), MEKANISM_CRUSHING.to_vec()));
    }
    if silentgear {
        out.push((SILENTGEAR_TIER5_KEY.to_owned(), SILENTGEAR_TIER5.to_vec()));
    }
    out
}
