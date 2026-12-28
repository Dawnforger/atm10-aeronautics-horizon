# Testing — Nullscape

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Package & policy invariants (`tests/logic`) | Unit | **PASS** (4/4) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | N/A (content-only mod, no Rust crate) |
| 3 | `cargo-horizon-mod build` + `check` | Package | **PASS** (659 B `.hmod`, `jar nullscape 1.2.14` SHA-512 verified) |
| 4 | Headless `horizon-client --headless --control` | Live | **PASS** (12/12 steps, 0 log errors, 5.92s) |

## Live Headless Verification (`tests/headless_result.json`)
- Loaded `dist/nullscape.hmod` (with staged local jar in `$HOME/.local/share/horizon/jars/<sha512>.jar`) on Horizon `nightly-2026-12-25-0342a42` (MC `26.4.1`).
- `Horizon: worldgen data loaded in 767.163944ms` / `Horizon: live features ready in 827.250814ms`.
- `place template nullscape:skeleton/1 0 80 0` → `Loaded template "nullscape:skeleton/1" at 0, 80, 0`.
- `place template nullscape:rift/start 24 80 0` → `Loaded template "nullscape:rift/start" at 24, 80, 0`.
- `execute in minecraft:the_end run tp @s 1500 100 1500` → succeeded (`minecraft:the_end` opens cleanly).
- `locate structure minecraft:end_city` → `The nearest minecraft:end_city is at [896, ~, 2096] (848 blocks away)`.
- `locate structure nullscape:dragon_skeleton` → command recognized & completed cleanly.
- Zero matches against forbidden log patterns (`failed to load mod`, `panicked at`, `invalid world generation field`, `could not open minecraft:the_end`, `live features unavailable`, `invalid data file`).

## Verified Horizon 0342a42 Gaps (Why Parity Is 15%)
- Horizon `mod_content.rs` explicitly refuses vanilla dimension/terrain overrides from mods (`data/minecraft/{dimension,dimension_type,worldgen/biome,worldgen/noise_settings,worldgen/density_function}`).
- Horizon `[[jar]]` does not apply `pack.mcmeta` overlays (`1-21-2-overlay`, `1-21-4-overlay`, `1-21-9-overlay`) and does not run `horizon-port-pack::upgrade` on jar data at load time.
- Excluded prefixes verified to fail/skip in Horizon 0342a42:
  - `data/nullscape/worldgen/biome` → `invalid world generation field: type` (breaks opening `minecraft:the_end`)
  - `data/nullscape/worldgen/noise` → `invalid world generation field: base_octave`
  - `data/nullscape/worldgen/density_function` → `invalid world generation field: left`
  - `data/nullscape/worldgen/configured_feature` & `configured_carver` → ignored (26.3+ renamed to `feature`/`carver`)
  - `data/nullscape/advancement/root.json` → skipped (`No key type in minecraft:loot_condition_type`)
- `/place structure nullscape:rift` and `/place structure nullscape:dragon_skeleton` return `"An unexpected error occurred"` (1.21 `processor_list` block state format `Name` vs 26.4.1), and natural spawns depend on the excluded `nullscape:shadowlands` biome.
