# Testing: Clean Swing (`cleanswing`)

## Asset Policy (`ARR_USE_JAR`)
- Clean Swing is **All Rights Reserved** (author: Raycoms).
- Zero files from `cleanswing-1.10-1.21.jar` are extracted or packaged into `mod/assets/`, `mod/data/`, or `dist/cleanswing.hmod`.
- External data tag layer `data/cleanswing` (`data/cleanswing/tags/block/ignore_block.json`, upstream default `["minecraft:torch"]`) is wired via `[[jar]]` in `mod/horizon-mod.toml` with verified SHA-512 (`73b9ceb4e16d81c9a121271b7c8bebaf25750cedee953a0d2faed43fdf21f2206031691fecfa06807e9e28f8e401c590febfaff71c51a3f73bd3e574dbe861d2`) and direct CDN URL `https://mediafilez.forgecdn.net/files/8746/293/cleanswing-1.10-1.21.jar`.

## Upstream Bytecode Audit (`com.ldtteam.cleanswing.CleanSwing`)
- Disassembled `com.ldtteam.cleanswing.CleanSwing` (`cleanswing-1.10-1.21.jar`, 1 class, 0 commands, 0 config files, 0 crouch/sneak bypass, 1 data tag).
- Verified every condition in `onBlock(PlayerInteractEvent.LeftClickBlock)`:
  1. Empty collision shape (`getCollisionShape.isEmpty()`).
  2. Non-null player and not `FakePlayer`.
  3. Block not in `#cleanswing:ignore_block`.
  4. Non-empty outline shape (`getShape.isEmpty()`).
  5. Entities inside `shape.bounds().move(pos)` filtered by `LivingEntity && isAttackable() && !sameUUID && (!OwnableEntity || owner != player) && !(entity instanceof Villager)`.
  6. `ItemAbilities.SWORD_SWEEP` sweeps all eligible entities; otherwise stops at first.
  7. Cancels block break and swings `MAIN_HAND` once when an entity is attacked.

## Parity Fixes Applied
1. **Normal armor stands vs marker stands (`rules.rs`, `game.rs`):** Removed blanket `minecraft:armor_stand` exclusion so normal (non-marker) armor stands remain attackable living entities matching upstream `CleanSwing.onBlock`, while skipping `ArmorStandFlags::marker` stands (queried only when `is_armor_stand_id(&kind)`).
2. **Creative vs invulnerable entities (`rules.rs`, `game.rs`):** Passed `attacker_is_creative` into `is_eligible_target` so creative players can hit `Invulnerable` entities inside grass.
3. **Flush safety & accurate swing (`rules.rs`, `game.rs`):** Added `block_pos` + `is_within_flush_range` (16-block same-tick teleport guard), player spectator/alive checks in `flush_pending_attacks`, and changed `player.attack(...).is_ok()` to `matches!(player.attack(...), Ok(true))` so refused/`cannotAttack`-blocked hits do not emit a false arm swing.
4. **Dimension key parity & player guards (`lib.rs`):** Guarded `left_click_block` against spectator/dead players and preferred `level.dimension().id(host)` before `player.dimension(host)` to match `level_tick_post`'s queue key identically.
5. **Client target self/spectator check (`lib.rs`, `game.rs`):** Used `host.local_player()` (entity ID, UUID, `is_creative`, falling back to `camera_entity()`), skipped when `local_player().is_spectator() == Some(true)`, and skipped marker armor stands client-side.

## Automated Verification (`bash ports/cleanswing/check.sh`)
- **Result:** PASS (exit 0, 0 warnings)
- **Logic tests (`tests/logic/`):** 14 passed, 0 failed
  - `valid_mod_id_and_constants`
  - `outline_world_aabb_translates_and_unions_boxes`
  - `outline_world_aabb_rejects_empty_degenerate_and_non_finite`
  - `outline_world_aabb_normalizes_reversed_corners`
  - `block_eligibility_respects_collision_ignore_tag_and_outline` (incl. `short_grass`, `tall_grass`, `cobweb`, `vine`, `fern`, `dead_bush`, `wall_torch`, `stone`, `bamboo`, `torch`, `water`)
  - `sword_sweep_detection_uses_tag_with_vanilla_fallback`
  - `entity_eligibility_excludes_self_owned_pets_villagers_and_non_living` (incl. `wandering_trader` eligible)
  - `normal_armor_stand_eligible_and_marker_excluded`
  - `invulnerable_entity_allowed_for_creative_skipped_for_survival`
  - `flush_range_check_accepts_nearby_and_rejects_teleport_or_non_finite`
  - `select_targets_sweeps_with_sword_and_picks_first_otherwise`
  - `select_targets_caps_at_max_targets_per_swing`
  - `pending_queue_dedups_merges_and_expires_other_dimensions`
  - `pending_queue_enforces_capacity_bound`
- **FakeHost / SDK tests (`mod/`):** 7 passed, 0 failed
  - `registers_cleanly_on_fake_host`
  - `pending_queue_flushes_and_clears_on_fake_host`
  - `fake_host_player_dimension_matches_level_dimension`
  - `fake_host_sword_stack_detection_handles_none_safely`
  - `fake_host_left_click_and_client_attack_guards_short_circuit`
  - `fake_host_pending_queue_multi_player_merge_and_stop_clear`
  - `hooks_subscribe_to_expected_hook_ids` (`LeftClickBlock`, `LevelTickPost`, `ServerStopping`, `ClientAttackTarget`)
- **Texture audit (`scaffold/texture_audit.py cleanswing`):** `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (`visual: n/a`, 0 declared blocks)
- **Package build & check:** PASS — `dist/cleanswing.hmod` (18,296 bytes, SHA-256 `d182230a369fb14027242af1e57b114226b4e3122318b27f59e0c969e44de81f`, `jar cleanswing 1.10 (73b9ceb4e16d): verified`, portable native library)

## Live Headless Spec (`tests/headless_spec.json`)
- Status: **pending `@verifier` wave_verify re-run** with updated `.hmod` and expanded spec.
- Probes:
  - Places `minecraft:short_grass`, `minecraft:torch`, `minecraft:tall_grass` (lower+upper), `minecraft:cobweb`, `minecraft:fern`, and `minecraft:wall_torch[facing=east]`
  - Asserts all 6 blocks placed cleanly
  - Verifies `minecraft:torch` matches `#cleanswing:ignore_block` (proving `[[jar]]` data layer loaded)
  - Verifies `short_grass`, `tall_grass`, `cobweb`, `fern`, and `wall_torch` do NOT match `#cleanswing:ignore_block`
  - Cleans up all placed blocks and checks logs for mod load / panic / unknown tag errors.

## Known Horizon 0342a42 API Gaps
1. `living_owner`, `entity_spectator`, and `entity_permanently_invulnerable` are server-only; `client_attack_target` conservatively skips tamed entities (`snapshot.tamed == Some(true)`) so the authoritative server `left_click_block` path checks all three.
2. `left_click_block` executes inside `as_guest` where `player_attack` returns `AttackRefused::Busy`; attacks and main-hand swing are deferred to `level_tick_post` in the same tick (with alive/spectator/target re-check and 16-block same-tick teleport guard).
3. Sweep capability uses `#minecraft:swords` (with vanilla sword ID fallback including `minecraft:copper_sword`) instead of NeoForge's `ItemAbilities.SWORD_SWEEP`.
4. Survival players skip `permanently_invulnerable` entities (creative players can hit them); upstream `Entity.isAttackable()` is true regardless of `Invulnerable`.
5. Automated live left-click combat swing against entities inside grass is not yet scriptable via `horizon-ctl`.
