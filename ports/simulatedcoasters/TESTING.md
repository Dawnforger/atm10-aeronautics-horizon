# Testing — Create: Coasters Simulated (`simulatedcoasters`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **9 passed, 0 failed** (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **6 passed, 0 failed** (0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Assets/Data | **OK** — 5 blocks, 6 items, 4 loot tables, 5 recipes (1 verbatim + 4 vanilla fallbacks), 89 assets, 0 invalid JSON |
| 4 | `cargo-horizon-mod build` + `check` | Package | **OK** — `dist/simulatedcoasters.hmod` (127,173 bytes, portable nightly, SHA-256 `2901e45d833135a0690cf673f7029364201d45a2a9bda21ef0077ff9d9632c55`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | `pending_native_build` (`tests/headless_spec.json` updated with real commands, items, block placement, and balloon pop check) |

## Test Coverage Summary
- **Pure-Rust rules (`tests/logic/src/lib.rs`)**: ID validation & bytecode-verified constants, cubic Bezier eval/tangent/arc-length/nearest_t/banked `TrackFrame`, anchor span & circular loop validation, chain lift RPM-to-BPS & accelerate/oppose stepping, cart link snap grid & tension break, `TrainLinkGraph` (degree ≤ 2, no self/duplicate/loops, unlink), rivet rotation cycling & wrapping, balloon hover factor/spring force/payload clamp & 3-tick cascade queue within 4.0 blocks, anchor network degree ≤ 2 / dye & axe undye / disconnect cleanup.
- **Horizon SDK (`mod/src/lib.rs`)**: `testing::with_mods` registration on `FakeHost`, `hears_projectile_impacts` opt-in, `register_commands` count check, `run_command` covering `status`, `bezier` (in-range & out-of-range), `chainlift`, `rivet cycle`, `balloon hover` (low & high), and unknown subcommand, `drain_due_balloons` phase gating & 3-tick drain, anchor/cart domain error enforcement.
- **Audit**: Verified `.hmod` contains only `['minecraft', 'simulatedcoasters']` data namespaces and `['simulatedcoasters']` asset namespace; zero `neoforge:obj`, `neoforge:conditions`, `block_state_property`, or `create:` JSON refs; all block `sounds` are real block IDs (`minecraft:netherite_block`, `minecraft:white_wool`); `features = ["testing"]` is strictly in `[dev-dependencies]`.
