# Testing — Nullscape

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Manifest, ARR policy, prefix hygiene, End City math & spec coverage (`tests/logic`) | Unit | **PASS** (10/10) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | N/A (content-only mod, no Rust crate) |
| 3 | `cargo-horizon-mod build` + `check` | Package | **PASS** (synced to `dist/nullscape.hmod`, SHA-512 verified) |
| 4 | Texture & ARR audit (`scaffold/texture_audit.py nullscape`) | Static | **PASS** (`ok: true`, `applicable: false` [0 blocks/items], `arr_leaks: 0`, `mod_asset_file_count: 0`) |
| 5 | Headless `horizon-client --headless --control` | Live | Pending `@verifier` re-run (`tests/headless_spec.json`, 38 steps) |

## Audit Fixes Applied (Deep Audit)
1. **Fixed silent vanilla `minecraft:amethyst_block` double-drop regression:** Removed `"data/minecraft/loot_table"` from `TAKE_PREFIXES`. Nullscape's `data/minecraft/loot_table/blocks/amethyst_block.json` uses MC 1.21 `"conditions"` (plural) and `"condition"` keys, which Horizon `0342a42` (`crates/horizon-world/src/loot.rs:2815, 4036, 4126, 4206`) ignores and `mod_content/old_names.rs` does not rewrite — keeping it dropped **2** amethyst blocks in the Overworld while ignoring `survives_explosion`, `random_chance: 0.125`, and `location_check` (`the_end`).
2. **Removed 93 dead/dangling `placed_feature` entries:** Removed `"data/nullscape/worldgen/placed_feature"` from `TAKE_PREFIXES` (83/93 reference excluded `nullscape:*` `configured_feature` files; 10/93 inline pre-26.3 `{"type": ..., "config": ...}` wrappers).
3. **Expanded `tests/headless_spec.json` (11 → 38 steps):** Covers all 4 template families (9 templates: `skeleton/{1,8}`, `gateway_platform{,2}`, `rift/{start,bottom_start,gateway1,gateway_neutral1,gateway_shadow1}`), 3 exact `assert_block` checks (`bone_block` at `18,80,32`, `end_stone_bricks` at `-16,80,0`, `blackstone` at `-32,80,6`), `/function nullscape:nullscape`, `/loot give @s mine` asserting `Dropped 1` `minecraft:amethyst_block` (proving no double-drop regression), `minecraft:the_end` opening + `locate structure minecraft:end_city` asserting exact seed-42 coords `[896, ~, 2096]` (mathematically proving Nullscape's `spacing=26, separation=18` override is live, since chunk `[56, 131]` is impossible under vanilla `20/11`), and `locate structure` on both `nullscape:dragon_skeleton` and `nullscape:rift`.
4. **Expanded `tests/logic` (4 → 10 unit tests):** Added compat-namespace check, full safe-prefix and excluded-prefix assertions, `build_content.py` ↔ `horizon-mod.toml` sync check, seed-42 End City spacing math proof, `headless_spec.json` coverage check, and `texture_audit.json` zero-leak check.

## Verified Horizon 0342a42 Gaps (Why Honest Parity Is 15%)
- `crates/horizon-client/src/mod_content.rs:3079,3091` explicitly refuses vanilla dimension/terrain overrides from mods (`data/minecraft/{dimension,dimension_type,worldgen/biome,worldgen/noise_settings,worldgen/density_function}`): `"a mod may not change vanilla's terrain; a world's data pack may"`.
- `[[jar]]` does not read `pack.mcmeta` overlays (`1-21-2-overlay`, `1-21-4-overlay`, `1-21-9-overlay`) and does not run `horizon-port-pack::upgrade` on jar layers at load time (`crates/horizon-mod-package/src/manifest/jar.rs:20-28`).
- Excluded prefixes verified from upstream jar + Horizon `0342a42` source:
  - `data/minecraft/loot_table` → 1.21 `conditions`/`condition` schema ignored by `loot.rs:2815,4036,4126,4206` (double-drop bug on `amethyst_block`).
  - `data/nullscape/worldgen/biome` → 1.21.0 schema (`carvers: {}`, `effects.*`), triggers `invalid world generation field: type` and breaks opening `minecraft:the_end`.
  - `data/nullscape/worldgen/noise` (60 JSON + 1 `.txt`) → 1.21 `firstOctave`/`amplitudes`, triggers `invalid world generation field: base_octave`.
  - `data/nullscape/worldgen/density_function` (91 files) → 1.21 `argument1`/`argument2`, triggers `invalid world generation field: left`.
  - `data/nullscape/worldgen/configured_feature` (98) & `configured_carver` (9) → ignored (26.3+ renamed to `feature`/`carver`).
  - `data/nullscape/worldgen/placed_feature` (93) → 83 reference excluded `configured_feature`s; 10 inline pre-26.3 `config` wrappers.
  - `data/nullscape/worldgen/configured_surface_builder` (2), `data/nullscape/end_island.json`, `data/nullscape/worldgen/dragon_skeleton_boneyard.json`, `data/c/worldgen` (2) → legacy/ignored.
  - `data/nullscape/advancement/root.json` → skipped (`No key type in minecraft:loot_condition_type`), references excluded biomes.
- All 5 `data/nullscape/worldgen/processor_list/*.json` files use 1.21 `"output_state": {"Name": ...}`, which fails `BlockStateJsonCodec::decode` (`crates/horizon-world/src/registry/json.rs:46` requires `"id"` or string), blocking `/place structure nullscape:rift` and `dragon_skeleton`; natural generation also depends on excluded `nullscape:shadowlands` biome.
- License compliance (`ARR_USE_JAR`, Stardust Labs License): zero upstream files copied or modified into `mod/assets/` or `mod/data/`; redistribution of modified Stardust Labs datapack files is expressly prohibited by `license.txt`.
