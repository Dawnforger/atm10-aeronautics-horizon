# Testing: Hellish Trials (`hellish_trials`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR`
- **Upstream jar:** `HellishTrials-neoforge-1.0.5.jar` (MC 1.21.1, DataVersion 3955, SHA-512 `1a8034fab1a8...aee1529e`)
- **Jar layer:** `[[jar]]` with `take = ["data/hellish_trials"]` (47 structures, 9 loot tables, 9 worldgen files, 1 biome tag; 0 assets; 0 bytes copied into `.hmod`)
- **Upstream code:** Architectury stub only (`HellishTrialsMain.init()` is empty, `hellish_trials.mixins.json` has zero mixins)

## Verification Results

Run `bash ports/hellish_trials/check.sh`:

1. **Pure-Rust logic tests (`tests/logic`):** **8 passed, 0 failed**
   - Identifier, dimension, namespace qualification checks
   - Structure (`nether_trial.json`) & placement (`minor_structures.json`) constants match jar
   - Vanilla `LegacyRandomSource` `RandomSpread` determinism & region bounds (`spacing=45`, `separation=25`, `salt=666888666`)
   - Euclidean region coordinates for negative chunks
   - Chebyshev `exclusion_zone` check (`minecraft:nether_complexes`, 10 chunks)
   - All 6 template pools, entry counts, total weights, and 44 pool-referenced unique templates (47 total NBTs)
   - Weighted pool selection wrap-around
   - All 8 spawner profiles, 2 vault profiles, 9 loot tables, and 5 schema gap entries
2. **Mod unit tests (`mod`):** **5 passed, 0 failed**
   - `/hellish_trials` command outputs (`info`, `status`, `pools`, `spawners`, `vaults`, `loot`, `compat`, `region`)
   - Negative chunk coordinates in `/hellish_trials region`
   - MC 1.21.1 → Horizon 26.4.1 loot table normalization (`functions`→`modifier`, `conditions`→`condition`, bare `item`/`empty`/`set_name`, `minecraft:fire_resistant`→`minecraft:damage_resistant`, `block_state_property`→`match_block`, empty arrays dropped)
   - `RuntimeState` `level_load` / `level_unload` tracking
3. **FakeHost SDK tests (`tests/sdk`):** **2 passed, 0 failed**
   - `HellishTrials` registers cleanly via `testing::with_mods` and `FakeHost::new()`
   - Command dispatch & loot upgrade smoke test with `FakeHost`
4. **Content build (`tools/build_content.py`):** Verified source jar SHA-512, enforced clean `mod/assets` & `mod/data` (zero ARR leak), wired `[[jar]]` via `cargo-horizon-mod horizon-mod use-jar --take data/hellish_trials`.
5. **Pack & check (`cargo-horizon-mod horizon-mod build` + `check`):**
   - Built `libhellish_trials.so` against pinned Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`
   - Output: `dist/hellish_trials.hmod` (20,634 bytes, SHA-256 `3bcec702b07a8afd680d355171fcc5e6a6f0b95e4204f3b107d4e1c85b50901b`)
   - Verified `[[jar]]` entry: `jar hellish_trials 1.0.5 (1a8034fab1a8): verified`
   - Audited `.hmod` entries: `['Cargo.lock', 'Cargo.toml', 'horizon-mod.toml', 'src/game.rs', 'src/lib.rs', 'src/loot_compat.rs', 'src/rules.rs', 'uses.json']` (0 `assets/` or `data/` files)
6. **Headless live spec (`tests/headless_spec.json`):** Pending orchestrator wave-level `horizon-launcher native-build`. Tests `/hellish_trials` subcommands (`info`, `pools`, `loot`, `spawners`, `vaults`, `region 0 0`, `compat`, `status`) including asserting `loot_seen=9` from the `[[jar]]` data layer!

## Tooling Note & Known Horizon 0342a42 Gaps

- **SDK staging quirk worked around:** `cargo-horizon-mod horizon-mod check` strips `[dependencies.horizon-mod-api]` when staging native mods against `sdk-whole`, but fails to strip `[dev-dependencies.horizon-mod-api]`. `FakeHost` tests live in `tests/sdk/` (outside `mod/Cargo.toml`) so both `horizon-mod check` and wave-level `native-build` succeed cleanly.
- **Data-layer compatibility bridged at runtime (2/5):** `loot_table_load` upgrades all 9 `hellish_trials:*` loot tables from MC 1.21.1 JSON (`functions`/`conditions`, bare `item`/`set_name`, `minecraft:fire_resistant`) to Horizon 26.4.1 (`modifier`/`condition`/`type`, `minecraft:damage_resistant: {"types": "#minecraft:is_fire"}`).
- **Remaining unbridged ARR `.nbt` gaps (3/5):** Unmodified structure NBTs (DataVersion 3955) inside the player's local jar still contain 1.21.1 `minecraft:generic.*` attribute names, `HandItems`/`ArmorItems`/`DropChances` + nested `minecraft:enchantments.levels`, and vault `config.key_item` `minecraft:fire_resistant` + JSON-string `minecraft:custom_name`. Because `hellish_trials` is `ARR_USE_JAR`, modified `.nbt` files cannot be redistributed in `.hmod`.
