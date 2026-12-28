# Testing — Oritech-Sable Compat

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 10/10 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 4/4 passed, 0 failed, 0 warnings |
| 3 | Content build (`tools/build_content.py`) | Content | PASS — 0 foreign/examplemod files, `assets/oritechsablecompat/lang/en_us.json` generated |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/oritechsablecompat.hmod` (27,850 bytes, portable, `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Pending orchestrator wave-level `native-build` (`tests/headless_spec.json` updated with real command assertions) |

## Bytecode Audit Summary

All 12 classes in `oritechsablecompat-0.2.0-RELEASE.jar` were disassembled with `javap -c -p` and verified against `mod/src/rules.rs`:
- `AutoPlayingSoundKeyFrameHandlerMixin`: 30-tick cooldown, `min(1.0, 1.0 / (dist / 4.0))` attenuation, 25.0 max distance, `[0.125, 8.0]` speed clamp, `rand * 0.15 + 1.0` random multiplier, `0.5` volume scale.
- `BlockOutlineRendererMixin`: `0.005` inflate, `0.7` alpha, facing rules for `LargeStorage`, `AugmentResearchStation`, `MultiblockMachine`, `RefineryModule`, and fallback `Other`.
- `EndericLaserBlockEntityMixin`: direction length bounds `[0.2, 3.2e7]`, `1.25` head advance, 64-iteration clip with `0.001` step and `1e-6` distance-squared epsilon, signed sum `manhattanDist` quirk preserved alongside L1 distance, energy formula with `/ 8` fast-breaking tag.
- `GenericPipeBlockMixin`: reach `5.0`, inverse pose transform of eye/view vectors, last-shape skip when an earlier shape was hit.
- `LaserArmRendererMixin`: `(0, 1.65, 0)` beam start offset, `0.06` lerp alpha, `0.03 + sin((t + pt) * 0.3) * 0.015` pulsing width, `0.2` core factor, fullbright `15728880`, `0.7` particle threshold, `0.6` back offset, `0.2` atomic forge Y offset.
- `NukeBlockMixin`: boring nuke (`power = 3.0`, `fire = true`, projected world center) vs `oritech:reactor_explosion_medium`.
- `NuclearExplosionEntityMixin` + `DirectionExplosionWaveMixin`: `size = 0` local default, radius `size + 7`, strength `200`, sound volume `30.0` / pitch `1.0`, wave generation ticks.
- `SubLevelAssemblyHelperMixin`: anchor/plot-center transform, COM vs rotation-point origin, early-return pipe fixup quirk (`match_upstream_early_return`).

## Fixes Made During Port Verification

1. Removed duplicate `namespaces = ["oritechsablecompat"]` from `mod/horizon-mod.toml` (`id` already owns that namespace; Horizon `manifest.rs` rejects listing `id` in `namespaces`).
2. Fixed `explosion_start` `?` operator in `Flow`-returning method and added wildcard arm for `#[non_exhaustive]` `BlockInteraction` in `mod/src/game.rs`.
3. Removed unused scaffold helpers (`tell`, `set_block`) in `mod/src/game.rs` to achieve zero warnings.
4. Upgraded `play_level_sound_at_position` to actually cancel and replay sounds at projected world coordinates via `LevelRef::play_sound` on `HostSide::Server` with an unwind-safe `ReentryGuard`.
5. Added `ReentryGuard` (`Drop`) to `explosion_start` as well so `reprojecting_explosion` always clears even on unwind.
6. Fixed `FakeHost` test compilation (`PermissionLevel::Owners`, `host.level.level()`, `mod_api::__private::built::ExplosionStart`, `PhaseOwner::scope(ModPhase::World)`), added assertions for server sound cancellation/replay and recursion guard, and documented `FakeHost`'s unimplemented `BackendMut::level_explode`.
7. Expanded `tests/logic/src/lib.rs` to 10/10 passing unit tests covering all helper functions in `mod/src/rules.rs`.
