# Testing: Hardened Armadillos (`hardenedarmadillos`)

## Automated Verification (`./check.sh`)

Run:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/hardenedarmadillos/check.sh
```

Latest verified run (2026-12-27):
- **1/4 Logic tests (`tests/logic`):** `11 passed; 0 failed` (pure Rust, zero Horizon types)
  - ID validation, loot table action routing (`armadillo_shed`, `brush/armadillo`, `entities/armadillo`, unrelated tables)
  - Player brush interaction filter (`minecraft:armadillo` + `minecraft:brush` only)
  - Dispenser brush filter (adult armadillo presence only)
  - `loot_drops` defense-in-depth suppression
  - Dispenser target block unit AABB calculation
  - `IngredientModifier.doApply` uniform `[1, 3]` scute distribution mirror
  - Clean-room tooltip target & wording
  - Command dispatch (`hardenedarmadillos`, `hardenedarmadillos info`, negative cases)
  - Pool JSON structure check
- **2/4 FakeHost SDK tests (`tests/host`):** `5 passed; 0 failed`
  - Registers cleanly with `mod_api::testing::with_mods` + `FakeHost::new()`
  - Loot table mutation clears `minecraft:gameplay/armadillo_shed` & `minecraft:brush/armadillo` while preserving `type` and `random_sequence`
  - Loot table mutation appends uniform `[1, 3]` `minecraft:armadillo_scute` pool to `minecraft:entities/armadillo` idempotently without removing existing pools
  - Unrelated loot tables left untouched
  - Unit `Direction` facing offsets verified
- **3/4 Content build (`tools/build_content.py`):** `ARR_USE_JAR` respected — zero upstream assets, models, sounds, or lang files extracted.
- **4/4 Pack & check `.hmod`:**
  - `cargo-horizon-mod build` -> `hardenedarmadillos.hmod` (14,213 bytes, SHA-256 `93f8c4190ccfb2c2a0baa46256a9d48c41f91121e6e589b2311d5322c9c84b8c`)
  - `cargo-horizon-mod check` -> compiled native `libhardenedarmadillos.so` cleanly against `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`
  - Nightly compatibility: **portable**
  - Output copied to `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/hardenedarmadillos.hmod`
  - `.hmod` archive audited: contains only `horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `src/{lib,game,rules}.rs`, and `uses.json`.

## Live / Headless Testing (`tests/headless_spec.json`)

Awaiting orchestrator wave-level `horizon-launcher native-build`.
Spec checks:
1. `/hardenedarmadillos` -> replies with `Hardened Armadillos active`
2. `/hardenedarmadillos info` -> replies with `1-3 armadillo scutes`
3. `/give @p minecraft:armadillo_scute 1` -> succeeds with `Armadillo Scute`
4. Forbidden log patterns for mod load failure, panic, or refusal.

## In-Game Manual Checklist (Post Native-Build)
1. Spawn an adult armadillo and wait >10 minutes (or set `scute_time` to `1` via NBT/command): confirm **no** scute drops, **no** `entity.armadillo.scute_drop` sound plays, and **no** `entity_place` event fires.
2. Right-click an adult armadillo with a `minecraft:brush`: confirm **no** scute drops, **no** brush sound plays, and the brush takes **0** durability damage.
3. Place a dispenser holding a `minecraft:brush` facing an adult armadillo and power it: confirm dispenser plays fail click (`1001`), drops **0** scutes, and brush takes **0** durability damage.
4. Confirm a dispenser facing an empty block or non-armadillo still behaves normally, and right-clicking a cow or feeding an armadillo a spider eye behaves normally.
5. Kill several armadillos: confirm each drops `1–3` `minecraft:armadillo_scute` items.
6. Hover over `minecraft:armadillo_scute` in inventory: confirm the amber clean-room tooltip line appears.

## Known Gaps
- No JEI plugin API in Horizon `0342a42` (`HardenedArmadillosJeiPlugin`); replaced with a clean-room `item_tooltip` on `minecraft:armadillo_scute`.
- `ARR_USE_JAR`: upstream `assets/hardenedarmadillos/lang/en_us.json` is not copied.
- `cargo-horizon-mod check` staging strips `horizon-mod-api` from `[dependencies]` but not `[dev-dependencies]`, so `FakeHost` SDK tests live in `tests/host/` instead of `mod/Cargo.toml`.
