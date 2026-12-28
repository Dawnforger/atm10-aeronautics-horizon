# Testing — Sophisticated Item Actions

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4) |
| 3 | Content build (`tools/build_content.py`, `ARR_USE_JAR`) | Policy | PASS (0 upstream assets extracted) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (portable, 34545 B, SHA-256 `39c605661197fbd740aedd504be3e017857f6a7c3bd986ba4de402926b7198f6`) |
| 5 | Headless `horizon-client --headless --control` | Live | pending wave-level `native-build` (`tests/headless_spec.json` ready) |

## Pure-Rust Logic Tests (`tests/logic/src/lib.rs`)
- `mod_id_and_constants_match_atm10a_jar` — verifies exact constants from `sophisticateditemactions-1.21.1-0.5.18.441.jar` (`HIGHLIGHT_RANGE=32`, `INTERACTION_RANGE=10`, highlight colors `5025616`/`4367861`, durations `40..=160`, `DEPOSIT_DIRECTIONS`, `NudgeConfig` defaults).
- `color_helpers_and_match_priority` — RGB/ARGB conversion and `MatchingStack > MatchingItem > NoMatch` priority.
- `highlight_duration_scales_with_distance` — linear scaling and clamping across `0..=100` blocks plus NaN/negative inputs.
- `range_group_key_and_chunk_tiling` — spherical distance check, canonical double-chest group keys, chunk-tiled query boxes guaranteed `<= 16` chunks.
- `wireframe_edges_and_flight_curve` — 12 inflated cube edges and parabolic flight arc sampling.
- `direction_dots_hide_close_center_and_group_nearby` — hiding targets within 10 blocks & ±25° yaw, grouping within 7°, green priority over blue.
- `deposit_prefers_matching_stack_then_nearest_container` — exact component match beats closer mismatched item, stack top-up before empty slot, unmatched slot tracking.
- `restock_scope_item_alternatives_and_recipe` — scope top-up, alternative-item fallback, and recipe-ingredient planning.
- `nudge_state_machine_respects_thresholds_cooldowns_and_suppression` — manual session tracking, thresholds (4/3/3), global cooldown (144000), small-container filtering (<27 slots), suppression after 5 uses.
- `wire_codecs_round_trip_and_reject_malformed` — deterministic encoding/decoding and bounds checks for `ClientAction` and `HighlightPacket`.

## Horizon SDK Tests (`mod/src/lib.rs`)
- `registers_cleanly_on_fake_host`
- `commands_report_status_config_and_reject_unknown_scope`
- `key_to_action_matches_bare_and_namespaced_ids`
- `highlight_payload_and_expiry_work_cleanly`

## Live Headless Spec (`tests/headless_spec.json`)
Tests `/sia status`, `/sia config recipe_restock false/true`, `/sia nudges`, placing a chest with cobblestone, `/sia highlight minecraft:cobblestone`, `/sia deposit hotbar`, and `/sia restock_item minecraft:cobblestone 20`.

## Notes
- `features = ["testing"]` is strictly in `[dev-dependencies]` of `mod/Cargo.toml`.
- Zero upstream ARR assets copied into `mod/assets/` or the `.hmod`.
- No foreign namespaces declared in `horizon-mod.toml`.
- Both deposit and restock execute container + player inventory writes inside a single `host.transaction(...)` so any slot refusal rolls back the entire move with zero dupe/loss risk.
