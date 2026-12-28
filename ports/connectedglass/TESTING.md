# Testing — Connected Glass

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12, 0 warnings) |
| 2 | Horizon SDK `FakeHost` + `install_parts_fixture` tests (`mod/`) | Integration | PASS (8/8, 0 warnings) |
| 3 | Content audit vs source jar (119 blocks, 301 recipes, 119 loot tables, 13 tags, 119 display names) | Parity | PASS (0 diffs, 0 ARR leaks in `.hmod`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (242,592 bytes, portable, `[[jar]]` SHA-512 verified) |
| 5 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`) | Live | pending wave-level `native-build` |

## What Was Audited & Fixed
- Removed duplicate `namespaces = ["connectedglass"]` from `mod/horizon-mod.toml` (Horizon 0342a42 automatically owns `id`, so repeating `id` in `namespaces` fails validation with `namespace connectedglass is listed twice`).
- Fixed tinted colored glass display name rule in `mod/src/rules.rs` to include `"Stained"` (e.g. `"Connecting Tinted Red Stained Glass"`), matching all 119 upstream `en_us.json` block names with 0 diffs.
- Updated `mod/src/lib.rs` SDK unit tests to match pinned Horizon 0342a42 API (`CommandInvocation::new`, `CommandSource::Console { permission: PermissionLevel::Owners }`, `BlockState` via captured `BlockKey`, `run_mod_command` feedback assertions on `FakeHost`, and `install_parts_fixture` verifying all 112 `GlassBeaconPart` registrations pass the real Registrar).
- Verified `tests/logic` covers `GlassType::from_id`, `GlassType::variant_count`, `GlassVariant::HARDNESS` (0 warnings).
- Verified `cargo-horizon-mod` confirms `[[jar]]` `connectedglass 1.1.14` (`c0db64151d85`), client-only `take = ["assets/connectedglass", "assets/minecraft/atlases"]`, and zero ARR assets inside `dist/connectedglass.hmod`.
