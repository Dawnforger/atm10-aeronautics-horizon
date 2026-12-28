# Testing: Ars Elemental (`ars_elemental`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang bundled in `mod/assets/` or `.hmod`)
- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1, commit `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Source jar inspected:** `ars_elemental-1.21.1-0.7.10.4.jar` (353 classes, 31 blockstates, 172 item models, 15 mob effects, 6 damage types)

## Automated Checks Run (`bash ports/ars_elemental/check.sh`)

| Stage | Result | Notes |
| --- | --- | --- |
| 1/4 Logic tests (`tests/logic`) | **10 passed, 0 failed** | Pure-Rust domain rules in `mod/src/rules.rs` (zero Horizon types): focus discounts/amplify/dampen, bangle hit effects & earth immunities, 48-piece armor parser & mana scaling, mana pool lifecycle, incoming/post-reduction damage math (earth 0.85x, water freeze 1.25x, air fall 1.25x, hellfire fire-res & armor bypass, mana shield absorption), mirror shield reflection, vorpal head cut, prism lens caps, siren shrine cycle, soulbound ledger, command parser. |
| 2/4 FakeHost SDK tests (`mod`) | **3 passed, 0 failed** | `registers_cleanly_on_fake_host`, `command_outputs_real_mod_metrics`, `combat_hooks_modify_and_cancel_damage_correctly` (tests `living_incoming_damage`, `entity_invulnerability_check`, and `living_damage_pre`). |
| 3/4 Content build (`tools/build_content.py`) | **OK** | Clean-room Horizon 26.4.1 declarations generated: 31 blocks (real vanilla block IDs for `sounds`), 101 non-block items, 15 mob effects (`rust` `-15%` armor, `mist` `-75%` follow_range), 6 damage types, 1 creative tab. `mod/assets/` verified empty. |
| 4/4 Pack & check `.hmod` | **OK** | Built `dist/ars_elemental.hmod` (62,242 bytes, SHA-256 `397e6325751f34d7dcbadd9497e73563032db79e9d9f1dd155f4d5e5849c86f7`) and native library `libars_elemental.so`. Verified 0 `assets/` entries and 0 foreign/compat `data/` namespace entries inside `.hmod`. |

## Headless Live Spec (`tests/headless_spec.json`)

Status: `pending_wave_native_build` (per instructions, `horizon-launcher native-build` is reserved for the orchestrator wave build).

Checks defined in `tests/headless_spec.json`:
- `/ars_elemental status` reports `effects=15`
- `/ars_elemental focus fire greater` reports `discount=25%`
- `/ars_elemental shield 3 120` reports `chance=75%`
- `/give @p ars_elemental:fire_focus 1`
- `/setblock 0 64 0 ars_elemental:everfull_urn`
- `/effect give @p ars_elemental:hellfire 5 0`
- `say headless_probe_ars_elemental_ok`

## Honest Parity & API Notes

- **Estimated parity:** `45%`
- **`[[jar]]` note:** `cargo-horizon-mod use-jar` resolves version `0.7.10.4` and stages cleanly into a custom `HORIZON_HOME`, but `cargo-horizon-mod check` performs a Modrinth SHA-512 lookup when no pinned HTTPS `url` is given, and `ars_elemental-1.21.1-0.7.10.4.jar` is CurseForge-only. `[[jar]]` was removed from `horizon-mod.toml` so `check.sh` passes cleanly offline.
- **Unported systems:** See `STATUS.json["gaps"]` for exact list (Ars Nouveau cross-mod glyphs/recipes, Curios slots, custom entities/AI/GeckoLib, 16 Mixins, worldgen, block-entity ticks).
