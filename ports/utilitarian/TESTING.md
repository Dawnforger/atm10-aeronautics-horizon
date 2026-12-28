# Testing — Utilitarian

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 17 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 7 passed, 0 failed |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS — 51 blocks, 6 items, 55 recipes, 0 ARR assets copied |
| 4 | `cargo-horizon-mod horizon-mod build` | Package + Native `.so` | PASS — `dist/utilitarian.hmod` (109,941 B) + `libutilitarian.so` (portable) |
| 5 | `cargo-horizon-mod horizon-mod check` (project dir) | Static | Host native check PASS; `wasm32-unknown-unknown` target missing in portable toolchain |
| 6 | `cargo-horizon-mod horizon-mod check dist/utilitarian.hmod` | Archive / Registry | BLOCKED — `jar utilitarian 1.21.1-0.19.2 (e12558d53456): not found by SHA-512` (CurseForge-only jar, not on Modrinth) |
| 7 | Headless `horizon-client --headless --control` smoke | Live | Pending orchestrator wave `native-build` (`tests/headless_spec.json` updated) |

## ARR Compliance Audit
- `mod/assets/` contains **only** clean-room 3-line Horizon 26.4.1 item model JSON pointers (`assets/utilitarian/items/*.json`).
- **Zero** textures, models, sounds, blockstates, or lang files were copied from `utilitarian-1.21.1-0.19.2.jar`.
- Player's local jar is wired as a **client-only** `[[jar]]` layer (`take = ["assets/utilitarian", "assets/minecraft/atlases"]`) via `cargo-horizon-mod horizon-mod use-jar`.
- `features = ["testing"]` is present **only** in `[dev-dependencies]` of `mod/Cargo.toml`.

## Pure-Rust Logic Tests (`tests/logic`)
17 tests covering:
- Catalog & identifier validation (`CORE_BLOCKS`, `DYE_COLORS`, `ITEMS`)
- Soliciting & trapped carpet helpers
- Config defaults & `toggle_feature`
- Snad growth height & age acceleration rules
- Lapis Lamp (server always 0, client reflects lit/inverted) & Inverted Redstone Lamp rules
- Angel Block mid-air target position & yaw-to-facing math
- Exact Java LCG slime chunk formula (determinism + ~10% distribution across 10,000 chunks)
- Redstone Clock state machine (cycling, wrap at 100, min clamp, enable/disable, output signal)
- TPS Meter & rolling TPS Tracker
- Well Behaved Dropper interval state machine
- Fluid Hopper 1000 mB tank fill/drain & tick gating
- Trowel weighted-random slot selection
- Wind Charge air refill, Better Sleep problem filter, lightning curse weights, mob despawn equipment drop rules
- `WorldIndex` spatial queries (muffler radius, nearest soliciting carpet, banner block, no-raider range, removal)
- `/utilitarian` command parser
- Small flower duplication predicate
- Constants & entity type predicates

## FakeHost SDK Tests (`mod/`)
7 tests covering:
- `registers_cleanly_on_fake_host`
- `better_sleep_clears_too_far_and_not_safe_only`
- `no_soliciting_and_no_raider_cancel_entity_join`
- `register_commands_exposes_utilitarian_tree`
- `sound_muffler_cancels_nearby_sound_only`
- `farmland_trample_respects_config_toggle`
- `run_mod_command_status_and_toggle` (caught & fixed literal-vs-argument parsing bug)
