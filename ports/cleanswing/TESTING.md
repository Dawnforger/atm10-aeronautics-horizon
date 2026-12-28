# Testing: Clean Swing (`cleanswing`)

## Asset Policy (`ARR_USE_JAR`)
- Clean Swing is **All Rights Reserved** (author: Raycoms).
- Zero files from `cleanswing-1.10-1.21.jar` are extracted or packaged into `mod/assets/`, `mod/data/`, or `dist/cleanswing.hmod`.
- External data tag layer `data/cleanswing` (`data/cleanswing/tags/block/ignore_block.json`) is wired via `[[jar]]` in `mod/horizon-mod.toml` with verified SHA-512 (`73b9ceb4e16d81c9a121271b7c8bebaf25750cedee953a0d2faed43fdf21f2206031691fecfa06807e9e28f8e401c590febfaff71c51a3f73bd3e574dbe861d2`) and direct CDN URL `https://mediafilez.forgecdn.net/files/8746/293/cleanswing-1.10-1.21.jar`.

## Automated Verification (`bash ports/cleanswing/check.sh`)
- **Result:** PASS (exit 0, 0 warnings)
- **Logic tests (`tests/logic/`):** 10 passed, 0 failed
  - `valid_mod_id_and_constants`
  - `outline_world_aabb_translates_and_unions_boxes`
  - `outline_world_aabb_rejects_empty_degenerate_and_non_finite`
  - `outline_world_aabb_normalizes_reversed_corners`
  - `block_eligibility_respects_collision_ignore_tag_and_outline`
  - `sword_sweep_detection_uses_tag_with_vanilla_fallback`
  - `entity_eligibility_excludes_self_owned_pets_villagers_and_non_living`
  - `select_targets_sweeps_with_sword_and_picks_first_otherwise`
  - `pending_queue_dedups_merges_and_expires_other_dimensions`
  - `pending_queue_enforces_capacity_bound` (includes `clear()`)
- **FakeHost / SDK tests (`mod/`):** 4 passed, 0 failed
  - `registers_cleanly_on_fake_host`
  - `pending_queue_flushes_and_clears_on_fake_host`
  - `fake_host_sword_stack_detection_handles_none_safely`
  - `hooks_subscribe_to_expected_hook_ids` (`LeftClickBlock`, `LevelTickPost`, `ServerStopping`, `ClientAttackTarget`)
- **API usage audit (`cargo-horizon-mod horizon-mod check --uses`):** PASS — 155 API items, portable nightly compatibility
- **Package build & check:** PASS — `dist/cleanswing.hmod` (16,504 bytes, SHA-256 `a4b97660f58ef5881068d53b3f9251a0331ec51d5a40058a62838ab4b4874b67`, `jar cleanswing 1.10 (73b9ceb4e16d): verified`)

## Live Headless Spec (`tests/headless_spec.json`)
- Status: **pending orchestrator wave-level `native-build`** (workers do not invoke `horizon-launcher native-build`).
- Probes:
  - Places `minecraft:short_grass` and `minecraft:torch`
  - Verifies `minecraft:torch` matches `#cleanswing:ignore_block` (proving `[[jar]]` data layer loaded)
  - Verifies `minecraft:short_grass` does NOT match `#cleanswing:ignore_block`
  - Cleans up probe blocks and checks logs for mod load / panic / unknown tag errors.

## Known Horizon 0342a42 API Gaps
1. `living_owner` is server-only; `client_attack_target` conservatively skips tamed entities (`snapshot.tamed == Some(true)`) so the authoritative server `left_click_block` path verifies ownership.
2. `left_click_block` executes inside `as_guest` (`lan_actions/packets.rs:305`) where `player_attack` returns `AttackRefused::Busy`; attacks and main-hand swing are deferred to `level_tick_post` in the same tick.
3. Sweep capability uses `#minecraft:swords` (with vanilla sword ID fallback) instead of NeoForge's `ItemAbilities.SWORD_SWEEP`.
4. `client_attack_target` runs on connected remote clients (`network/remote/interaction_actions.rs:115`) and `left_click_block` runs on server `StartDestroyBlock` packets (`lan_actions/packets.rs:305`).
