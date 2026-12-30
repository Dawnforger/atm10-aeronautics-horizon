# Testing Report: Modular Force Field System (`mffs`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang copied; verified `arr=0`, zero `.png`/`.ogg`/`lang/` entries, `NOTICE` bundled at `.hmod` root)
- **Source jar:** `mffs-5.4.44.jar` (`3,328,937` B, SHA-512 `a63689819b43d8a73a76ed6bf341cfbf4183841e3165969ba7c1cd6b7f83b5a0205f68075cf2edb48d826e75d1172f51413a580d1287f4130ba05bd1093df70b`, verified exact match against `~/.local/share/horizon/jars/a63689819b43...jar`)
- **Artifact:** `dist/mffs.hmod` (`82,694` B, `162` entries, SHA-256 `4889f38f6ac20844f95e830059516c0c3d7d0d84f432b7885ba783c6490023ab`)

## Verification Summary

| Stage | Result | Details |
| --- | --- | --- |
| Logic unit tests (`tests/logic/`) | **12 / 12 passed** | `Config` defaults, Fortron capacity formulas, all 25 module costs, Coercion Deriver Derive/Integrate/catalyst fallback, Fortron Capacitor range/rate/`EQUALIZE`/`DISTRIBUTE`/`DRAIN`, Projector modes + `Dome` + translation + speed/amplifier/cost, Biometric & Interdiction security rules (incl. new `BypassDefense` / `BypassConfiscation` + `allow_op_biometry_override=false` regression checks), custom bounds & SplitMix64 frequency generation, `FrequencyGrid` cleanup |
| `FakeHost` SDK tests (`mod/`) | **2 / 2 passed** | `registers_cleanly_on_fake_host`, `explosion_and_spawn_hooks_protect_mffs_state` (0 compiler warnings in `mffs`) |
| Content generation (`tools/build_content.py`) | **OK** | 6 blocks, 40 items, 45 clean-room `assets/mffs/items/*.json` pointers, 3 clean-room block model overrides (`force_field`, `biometric_identifier`, `biometric_identifier_active`), clean-room `assets/minecraft/atlases/blocks.json` (`12` `minecraft:single` entries), 44 converted 26.4.1 recipes (0 dict ingredients), 5 loot tables (singular `condition`), `damage_type/field_shock.json`, `bypasses_armor.json` (`required: false`), creative tab (`Modular Force Field System`), synced `mod/NOTICE` |
| `cargo-horizon-mod horizon-mod build` | **OK** | `mod/target/horizon-mod/mffs.hmod` -> `dist/mffs.hmod` (`82,694` B, `162` entries, `NOTICE` included) + `libmffs.so`, `Nightly compatibility: portable` |
| `texture_audit.py mffs` | **100% OK** | `mffs tex=100% ok=True blk=6/6 itm=45/45 furn=0 fb=0 ldr=0(up:3) mtex=0 arr=0` |
| `cargo-horizon-mod horizon-mod check mffs.hmod` | **External hash gap** | `jar mffs 5.4.44 (a63689819b43): not found by SHA-512` — ATM10A's CurseForge jar hash differs from Modrinth's `mffs-5.4.44.jar` hash (`a62f9d295829a59c...`). Verified staged locally in `~/.local/share/horizon/jars/`; no URL spoofed. |
| Headless live test | **Ready** | Updated idempotent `tests/headless_spec.json` (`44` steps): all `/mffs` commands (all 5 calc shapes + `status`/`config`/`freq random`), open-air `y=100` over `y=99` stone floor placing all 6 declared blocks, `loot give @p mine` + `assert_inventory` on all 5 loot-table blocks, item grants, and strict forbidden log patterns |

## Fixes Applied in This Audit

1. **Eliminated all 4 custom-loader hits (`ldr=4 -> 0`, `tex=87% -> 100%`):**
   - Overrode `assets/mffs/models/block/force_field.json` (replaced `loader: "mffs:force_field"` with `parent: "mffs:block/force_field_default"`).
   - Overrode `assets/mffs/models/block/biometric_identifier.json` and `biometric_identifier_active.json` (replaced `loader: "neoforge:composite"` with clean-room 7-element vanilla console models using `mffs:model/biometric_identifier_{off,on}` and `-22.5°` tilted screen). This also eliminated the item loader hit (`item/biometric_identifier` parents `block/biometric_identifier_active`).
2. **Replaced `neoforge:namespaced_directory` in `assets/minecraft/atlases/blocks.json`:**
   - Removed `"assets/minecraft/atlases"` from `[[jar]] take` in `mod/horizon-mod.toml` (`take = ["assets/mffs"]`).
   - Generated clean-room `mod/assets/minecraft/atlases/blocks.json` with 12 vanilla `minecraft:single` entries (`11` `mffs:model/*` sprites + `mffs:fluid/fortron`).
3. **Fixed `minecraft:bypasses_armor` / `bypasses_shield` tag load error:**
   - Marked `mffs:field_shock` as `{"id": "mffs:field_shock", "required": false}` in `data/minecraft/tags/damage_type/bypasses_armor.json`.
4. **Fixed Interdiction Matrix security enforcement bug (`rules.rs`, `lib.rs`):**
   - `FrequencyGrid::check_permission` previously fell through to `_ => false` for `BypassDefense` and `BypassConfiscation`, causing `server_tick` warnings/shocks/confiscations to never fire on intruders. Also removed the double negation and hardcoded `*is_op ||` in `server_tick` so `allow_op_biometry_override = false` is respected and checked against player position `*ppos`. Added regression assertions in `tests/logic/src/lib.rs`.
5. **Bundled `NOTICE` inside `.hmod`:**
   - `tools/build_content.py` now copies `ports/mffs/NOTICE` to `mod/NOTICE` so `cargo-horizon-mod build` includes it at the root of `dist/mffs.hmod`.
6. **Upgraded creative tab title** to `"Modular Force Field System"` (matching upstream `itemGroup.mffs.main`).
7. **Schema & compliance audit:**
   - All 44 recipes use flattened string ingredients (`0` dict ingredients); tags restricted to `#c:ingots/steel` (provided), `#minecraft:coals`, `#minecraft:wool`.
   - All 5 block loot tables use singular `"condition": {"type": "minecraft:survives_explosion"}`, int `"rolls": 1`, no `"bonus_rolls"`.
   - All 6 declared blocks match their blockstate properties (`active`, plus `facing` on `biometric_identifier`); all 40 standalone items match upstream jar `en_us.json` 1:1.
   - `mod/Cargo.toml`: `features = ["testing"]` is ONLY in `[dev-dependencies]`.
   - `mod/src/lib.rs`: each `BlockEntityPart` attached ONLY via `r.block_entity_part(...)`; commands strip `minecraft:` from `<mode:id>`.
