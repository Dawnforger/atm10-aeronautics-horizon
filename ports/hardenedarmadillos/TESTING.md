# Testing: Hardened Armadillos (`hardenedarmadillos`)

## Audit Fixes Applied (2026-12-28)
1. **Fixed `entity_interact` `InteractionResult::Fail` fall-through bug (`mod/src/lib.rs`, `mod/src/rules.rs`):**
   - Horizon `0342a42` SDK explicitly documents that on `entity_interact`, `Fail`, `Pass`, and `TryWithEmptyHand` **fall through** to the entity's own interaction (`Armadillo.mobInteract`), so returning `Fail` did not prevent the brush sound or durability damage.
   - Replaced it with `BrushActionPart` (`#[mod_api::horizon_part] impl ItemPart`), attached to `minecraft:brush` in `Hooks::register`, denying only `"brush_brush"` in `can_perform_action` (checked by `Armadillo.mobInteract` on both server and client prediction, without swallowing off-hand interactions or affecting archaeology brushing).
2. **Fixed ambiguous tooltip color packing (`mod/src/game.rs`, `mod/src/rules.rs`):**
   - `item_tooltip` docs specify line color `"as rgba packs it (u32::MAX keeps the text's own)"`, conflicting with the prior raw ARGB constant `0xFFFF_C864`.
   - Switched to `TextStyle.color = Some("#FFC864")` with sentinel line color `u32::MAX` (`game::apply_scute_tooltip`).
3. **Upgraded `tests/headless_spec.json` from smoke-only to live loot-table verification:**
   - Tests `/hardenedarmadillos`, `/hardenedarmadillos info`, `clear @s`, live `/loot give @s loot minecraft:gameplay/armadillo_shed` (`Dropped 0 items`), live `/loot give @s loot minecraft:brush/armadillo` (`Dropped 0 items`), `clear @s minecraft:armadillo_scute` (`No items were found`), live `/loot give @s loot minecraft:entities/armadillo` (`assert_inventory minecraft:armadillo_scute min=1`), and post-drop `clear` (`Removed`).

## Automated Verification
- **1/4 Logic tests (`tests/logic`):** `12 passed; 0 failed` (pure Rust, zero Horizon types)
  - ID validation, loot table action routing (`armadillo_shed`, `brush/armadillo`, `entities/armadillo`, unrelated tables)
  - Player brush filter & `can_perform_brush_action` (`brush_brush` denied; unrelated abilities & case variants unchanged)
  - Dispenser brush filter (adult armadillo presence, empty/case edge cases)
  - `loot_drops` defense-in-depth suppression
  - Dispenser target block unit AABB across all 6 cardinal directions
  - `IngredientModifier.doApply` uniform `[1, 3]` scute distribution including exact bucket boundaries (`0.0`, `0.333`, `0.334`, `0.666`, `0.667`, `0.999`)
  - Clean-room tooltip target, `#FFC864` hex format, `u32::MAX` sentinel, and ARR wording guard
  - Command dispatch (`hardenedarmadillos`, `hardenedarmadillos info`, whitespace, leading slash, case sensitivity, negative cases)
  - Pool JSON structure check (uniform `[1, 3]`, `rolls: 1`, no `replace: true`)
- **2/4 FakeHost SDK tests (`tests/host`):** `8 passed; 0 failed`
  - Registers cleanly via `mod_api::testing::with_mods` + `FakeHost::new()` and verifies `BrushActionPart::can_perform_action` denies `brush_brush` while preserving `shears_harvest`
  - Loot table mutation clears `minecraft:gameplay/armadillo_shed` & `minecraft:brush/armadillo` preserving `type` and `random_sequence`
  - Loot table mutation appends uniform `[1, 3]` `minecraft:armadillo_scute` pool to vanilla 26.4.1 `minecraft:entities/armadillo` (which has **no** `pools` key) idempotently
  - Loot table mutation preserves existing pools on `minecraft:entities/armadillo` idempotently
  - Unrelated loot tables left untouched
  - `game::apply_scute_tooltip` sets `TextStyle.color == Some("#FFC864")` and tuple color `== u32::MAX`
  - `register_commands` registers both usages; `run_mod_command` writes `host.commands.feedback` and returns `Flow::Cancel` for both mod commands and `Flow::Continue` for unrelated commands
  - Unit `Direction` facing offsets verified
- **3/4 Content build (`tools/build_content.py`):** `ARR_USE_JAR` respected — zero upstream assets, models, sounds, or lang files extracted.
- **4/4 Pack & check `.hmod`:**
  - `cargo-horizon-mod build` -> `hardenedarmadillos.hmod` (`15,018` bytes, SHA-256 `d10c83f4ce13cc56851f1577bc72beb6785fd656f2de62e7943dbf32f958f2eb`, 7 entries: `horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `src/{lib,game,rules}.rs`, `uses.json`)
  - Native `.so` built cleanly against `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`
  - `cargo-horizon-mod check` (project mode in `mod/`): **rc=0**, `172` API items, **Nightly compatibility: portable**
  - Note: `check.sh` line 26 (`cargo-horizon-mod check "$HMOD"`) exits `1` with `error: jar hardenedarmadillos 1.21.1-0.2.0 (a9215451dcbf): not found by SHA-512` even though the exact verified jar is present at `~/.local/share/horizon/jars/a9215451dcbf424ec7fb1c2a13bbc327bd627f5b889aa001746953d6ce92b1f9ec25c18af160c487c84ce60df58ba433994b37b5084ea24dccd53cdff3600efe.jar` (standalone archive check lookup quirk; `texture_audit.py` reports `jar_errors: []`).
  - Output synced to `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/hardenedarmadillos.hmod`
- **Texture audit (`scaffold/texture_audit.py hardenedarmadillos`):**
  - `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
  - `jar_errors: []`, `arr_leaks.count: 0`, `mod_asset_file_count: 0`, `lang.sources: ["jar:assets/hardenedarmadillos/lang/en_us.json"]`, `visual: n/a` (0 declared blocks)

## Live / Headless Testing (`tests/headless_spec.json`)
Awaiting `@verifier` `scaffold/wave_verify.py hardenedarmadillos` run against the rebuilt `.hmod`.
Spec steps (11 steps):
1. `hardenedarmadillos` -> `assert_message`: `Hardened Armadillos active`
2. `hardenedarmadillos info` -> `assert_message`: `1-3 armadillo scutes`
3. `clear @s`
4. `raw command "loot give @s loot minecraft:gameplay/armadillo_shed"` -> contains `Dropped 0 items`
5. `raw command "loot give @s loot minecraft:brush/armadillo"` -> contains `Dropped 0 items`
6. `raw command "clear @s minecraft:armadillo_scute"` -> contains `No items were found`
7. `loot give @s loot minecraft:entities/armadillo` -> `assert_inventory minecraft:armadillo_scute min=1`
8. `raw command "clear @s minecraft:armadillo_scute"` -> contains `Removed`
9. Forbidden log patterns: load failure, panic, refusal.

## Known Gaps
- No JEI plugin API in Horizon `0342a42` (`HardenedArmadillosJeiPlugin`); replaced with a clean-room `item_tooltip` on `minecraft:armadillo_scute`.
- `ARR_USE_JAR`: upstream `assets/hardenedarmadillos/lang/en_us.json` is not copied.
- Dispenser sound/durability suppression relies on `host.living(entity)` returning `Some` for the armadillo in front (loot stays suppressed via `loot_table_load`/`loot_drops` regardless).
- Upstream quirk noted: `hardenedarmadillos.mixin.json` lists `MixinArmadillo` under `"client"`, whereas this Horizon port enforces shedding/brushing prevention authoritatively on both sides.
- `cargo-horizon-mod check <file.hmod>` fails its standalone `[[jar]]` SHA-512 lookup despite the jar being present in `~/.local/share/horizon/jars/`; project-level `cargo-horizon-mod check` passes with `rc=0`.
- `cargo-horizon-mod check` staging strips `horizon-mod-api` from `[dependencies]` but not `[dev-dependencies]`, so `FakeHost` SDK tests live in `tests/host/`.
