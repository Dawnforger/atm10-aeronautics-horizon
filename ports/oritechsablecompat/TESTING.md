# Testing — Oritech-Sable Compat

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 11/11 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 6/6 passed, 0 failed, 0 warnings |
| 3 | Content build (`tools/build_content.py`) | Content | PASS — 0 foreign/`examplemod` files, `assets/oritechsablecompat/lang/en_us.json` generated, `mod/NOTICE` synced |
| 4 | Texture audit (`scaffold/texture_audit.py`) | Assets | PASS — `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/oritechsablecompat.hmod` (30,268 bytes, portable, `NOTICE` bundled at root, `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, SHA-256 `8f1a5d1db2af0c11b0a47539bb8cd9f3c0da15c678439f6fb676192d778ec524`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | Pending `@verifier` `wave_verify.py` re-run (`tests/headless_spec.json` expanded to all 9 commands + `recipes: invalid ingredient` / `invalid data file` forbidden) |

## Bytecode Audit Summary

All 12 classes in `oritechsablecompat-0.2.0-RELEASE.jar` were disassembled with `javap -c -p` and verified against `mod/src/rules.rs`:
- `Config`, `OritechSableCompatMod`, `OritechSableCompatModClient`: empty `ModConfigSpec`, MDK `onServerStarting`/`onClientSetup` logs, `IConfigScreenFactory`.
- `AutoPlayingSoundKeyFrameHandlerMixin`: 30-tick cooldown, `min(1.0, 1.0 / (dist / 4.0))` attenuation, 25.0 max distance, `[0.125, 8.0]` speed clamp, `rand * 0.15 + 1.0` random multiplier, `0.5` volume scale, trimmed `Float.parseFloat` behavior on `"|"`.
- `BlockOutlineRendererMixin`: `0.005` inflate, `0.7` alpha, in-place unstable container preview anchor + 3 source tags (`UNSTABLE_CONTAINER_SOURCE_TAGS`), facing rules for `LargeStorage`, `AugmentResearchStation`, `MultiblockMachine`, `RefineryModule`, and fallback `Other`. (Upstream note: `getFacingFromState` returns `null` in jar; Rust takes explicit `state_facing`.)
- `EndericLaserBlockEntityMixin`: direction length bounds `[0.2, 3.2e7]`, `1.25` head advance, 64-iteration clip with `0.001` step and `1e-6` distance-squared epsilon, `select_basic_raycast_hit`, `should_expand_area_mining` (`> 1`), `resolve_laser_target_pos` (`MachineCoreBlock.USED` controller redirect), `visual_target_in_sublevel` projecting via logical pose then inverting via render pose, signed sum `manhattanDist` quirk preserved alongside L1 distance, energy formula with `/ 8` fast-breaking tag.
- `GenericPipeBlockMixin`: reach `5.0`, inverse pose transform of eye/view vectors, last-shape skip when an earlier shape was hit.
- `LaserArmRendererMixin`: `(0, 1.65, 0)` beam start offset, `0.06` lerp alpha, `0.03 + sin((t + pt) * 0.3) * 0.015` pulsing width, `0.2` core factor, fullbright `15728880`, outer beam ARGB colors `0x998AF2DF` (`-1718947105`) and `0x99135B50` (`-1726784688`), `0.7` particle threshold, `0.6` back offset, `0.2` atomic forge Y offset.
- `NukeBlockMixin`: boring nuke (`power = 3.0`, `fire = true`, projected world center, `minecraft:block.lava.pop`) vs `oritech:reactor_explosion_medium` (`minecraft:entity.tnt.primed`).
- `NuclearExplosionEntityMixin` + `DirectionExplosionWaveMixin`: `size = 0` local default, radius `size + 7`, strength `200`, sound volume `30.0` / pitch `1.0`, wave generation ticks.
- `SubLevelAssemblyHelperMixin`: anchor/plot-center transform, COM vs rotation-point origin, early-return pipe fixup quirk (`match_upstream_early_return`).

## Fixes Made During Wave 6 Deep Audit

1. **Bundled `NOTICE` inside `.hmod` root**: added `mod/NOTICE` and updated `tools/build_content.py` to keep `mod/NOTICE` synced from `NOTICE` (verified present in `dist/oritechsablecompat.hmod` via `zipfile`: `444 NOTICE`).
2. **Aligned `mod/Cargo.toml` version** (`0.1.0-alpha.1` -> `0.2.0-alpha.1`) to match `mod/horizon-mod.toml`.
3. **Fixed `game::arg_str` for Horizon `<id:id>` arguments**: now accepts both `CommandArgumentValue::Id` and `CommandArgumentValue::String` (returns `Option<String>`); `game::arg_f64` also accepts `Integer` defensively.
4. **Fixed `rules::visual_target_in_sublevel` block-target bug**: previously computed `render_pose.inv(render_pose.fwd(center))` (a no-op); now mirrors bytecode by projecting via `sublevel_last_pose` (logical pose) then inverting via `sublevel_render_pose`.
5. **Closed remaining bytecode-audit gaps in `rules.rs`**:
   - `parse_sound_keyframe` now `.trim()`s volume/pitch fields like Java `Float.parseFloat`.
   - Added `UNSTABLE_CONTAINER_SOURCE_TAGS`, `resolve_preview_anchor`, `is_valid_unstable_container_source` (`BlockOutlineRendererMixin`).
   - Added `should_expand_area_mining`, `resolve_laser_target_pos`, `select_basic_raycast_hit` (`EndericLaserBlockEntityMixin`).
   - Added `BEAM_OUTER_COLOR_START` (`0x998AF2DF`) / `BEAM_OUTER_COLOR_END` (`0x99135B50`) (`LaserArmRendererMixin`).
   - Added `BORING_NUKE_SOUND_ID`, `REACTOR_NUKE_SOUND_ID`, `REACTOR_EXPLOSION_MEDIUM_BLOCK_ID`, and `sound_id` on `NukePrimePlan` (`NukeBlockMixin`).
6. **Hardened `mod/src/lib.rs`**:
   - Validate `rules::is_valid_id` on `plot add`.
   - Only increment `commands_run` when a known subcommand matches (not on `_ => return None`).
   - Skip identity-pose plots in `explosion_prime` for consistency with `explosion_start` and `play_level_sound_at_position`.
   - Surface `sound={sound_id}` in `nuke_plan` output while preserving existing assertion substrings.
7. **Expanded tests & headless spec**:
   - `tests/logic/src/lib.rs`: 11/11 passing unit tests (added `bytecode_audit_helpers_and_constants` + distinct logical/render pose test).
   - `mod/src/lib.rs`: 6/6 passing `FakeHost` SDK tests (added `id_argument_variant_and_edge_cases` testing `CommandArgumentValue::Id`, invalid IDs, unknown subcommand counter, integer-to-number, reversed bounds, reactor `nuke_plan`, and `identity_plot_and_client_sound_behave_safely` testing identity plots, `explosion_prime`, and `HostSide::Client(&mut host)`).
   - `tests/headless_spec.json`: expanded to exercise all 9 commands (`status`, `plot add`, `plot list`, `project`, `laser_energy`, `sound_params`, `nuke_plan` boring+reactor, `plot remove`, `plot clear`) and added `recipes: invalid ingredient` + `invalid data file` to `forbidden_log_patterns`.

## Earlier Port Verification Fixes (Retained)

1. Removed duplicate `namespaces = ["oritechsablecompat"]` from `mod/horizon-mod.toml`.
2. Fixed `explosion_start` `Flow` handling and wildcard `BlockInteraction` arm in `mod/src/game.rs`.
3. Server-side `play_level_sound_at_position` cancels and replays sounds at projected world coordinates with unwind-safe `ReentryGuard`.
4. `explosion_start` uses `ReentryGuard` (`Drop`) so `reprojecting_explosion` always clears even on unwind.
