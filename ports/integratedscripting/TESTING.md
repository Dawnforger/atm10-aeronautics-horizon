# Testing — IntegratedScripting (`integratedscripting`)

## Declared Content
- **Declared blocks (3):** `integratedscripting:mendesite`, `integratedscripting:scripting_drive`, `integratedscripting:part_terminal_scripting`
- **Declared items (4):** `integratedscripting:mendesite`, `integratedscripting:scripting_drive`, `integratedscripting:part_terminal_scripting`, `integratedscripting:scripting_disk`
- **Block entity types (1):** `integratedscripting:scripting_drive` (`exposedDiskId` NBT int synced on insert/extract, default `-1`)
- **Data component types (1):** `integratedscripting:disk_id`
- **Creative tabs (1):** `integratedscripting` (`itemGroup.integratedscripting`)
- **Namespaces in `horizon-mod.toml`:** `[]` (owned `integratedscripting` only; zero foreign namespaces)
- **Attribution inside `.hmod`:** `NOTICE` (241 B) + `data/integratedscripting/license/license-graal.txt` (1,978 B)

## Deep Audit Fixes Applied
1. **License/NOTICE bundling (`tools/build_content.py`):** Copies `NOTICE` and lowercase `license-graal.txt` into `mod/` / `mod/data/integratedscripting/license/` so both are packed inside `dist/integratedscripting.hmod`.
2. **Model particle textures (`tools/build_content.py`):** Added `"particle": "#front"` on `models/block/terminal.json` (previously missing) and explicit `"particle": "integratedscripting:block/scripting_drive_side"` on `models/block/scripting_drive.json`.
3. **Orientable placement parity (`mod/src/lib.rs`, `mod/src/rules.rs`):** Added separate `DrivePlacementPart` (horizontal facing matching `BlockScriptingDrive.getStateForPlacement` via `horizontal_facing_from_yaw`) and `TerminalPlacementPart` (6-way facing from clicked face). Both are distinct structs from `DriveBePart` (no double-attachment).
4. **BlockEntity NBT sync & non-losing disk drops (`mod/src/game.rs`, `mod/src/lib.rs`):** Syncs `exposedDiskId` (`Tag::Int`) on `scripting_drive` BE NBT on insert/extract and ensures `exposedDiskId` defaults to `-1` in `block_entity_update_tag`. Disk extraction and `break_block` fall back to `level.pop_resource` when inventory insertion fails or no acting player exists (and refuse removal if neither succeeds on extract).
5. **Log persistence bugfix (`mod/src/rules.rs`, `mod/src/game.rs`):** Added `dirty_logs` tracking in `ScriptingData` so `.stdout`/`.stderr` files flush on save even when script source text was not edited; switched temp filename to `format!("{}.tmp", target.display())` to prevent `a.js` / `a.mjs` `.tmp` collisions.
6. **Command robustness (`mod/src/lib.rs`, `mod/src/rules.rs`):** Handled `CommandArgumentValue::Id` alongside `String` in `run_invocation`; added quote/bracket-aware `split_eval_args` so `/iscript eval` handles arrays (`[1, 2, 3, 4]`) and quoted strings with spaces.
7. **Clean-room JS engine parity (`mod/src/js.rs`, `mod/src/rules.rs`):** Added `Array.{forEach,some,every,find,indexOf,slice,concat,reverse}`, `String.{split,slice,substring,indexOf,replace}`, `Object.{values,entries}`, `Array.isArray`, safe recursive-descent `JSON.parse`, `parseInt`, `parseFloat`, `Number`, `String`, `Boolean`, `console.warn`, and `idContext.ops.{arithmeticModulus,relationalNotEquals,relationalLte,relationalGte}` (plus matching entries in `integratedscripting.d.ts`).

## Automated Verification (`check.sh` + `texture_audit.py`)

```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/integratedscripting/check.sh
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py integratedscripting
```

Latest result (**PASS**, exit 0, 0 warnings):
- **1/4 Pure-Rust Logic Tests (`tests/logic`):** `22 passed; 0 failed`
  - Original 18 tests plus `horizontal_facing_from_yaw_matches_mc`, `split_eval_args_respects_quotes_and_brackets`, `dirty_log_tracking_marks_without_source_edit`, and `js_extended_array_string_object_and_json_parse`.
- **2/4 FakeHost SDK Tests (`mod`):** `10 passed; 0 failed`
  - Original 7 tests plus `command_eval_handles_arrays_and_quoted_strings_with_spaces`, `run_invocation_accepts_id_argument_variant`, and `command_errors_and_log_capture_work`.
- **3/4 Content Build (`tools/build_content.py`):**
  - `[PERMISSIVE] data={'copied': 4, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0} assets=56 models_fixed=6 licenses=['UPSTREAM-LICENSE-graal.txt']`
- **4/4 Pack & Check `.hmod`:**
  - `dist/integratedscripting.hmod` (107,595 bytes, 81 files, SHA-256 `e18cebc7855947d66587c95a211d821403f0a1ed2ad7f157b5cb8a2a2e1bac2f`, portable `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`)
- **Texture Audit:**
  - `integratedscripting tex=100% ok=True blk=3/3 itm=4/4 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- **MC 26.4.1 Loot Table Schema (`tools/build_content.py`):**
  - `part_terminal_scripting.json` & `scripting_drive.json` use pool `"condition": {"type": "minecraft:survives_explosion"}` (no legacy `"conditions": [...]`).
  - `scripting_drive.json` uses entry `"modifier": {"type": "minecraft:copy_components", "include": ["minecraft:custom_name"], "source": "block_entity"}` (no legacy `"functions": [...]`).

## Headless Live Test Spec (`tests/headless_spec.json`)
Awaiting `@verifier` execution of `wave_verify.py` + `visual_block_check.py`. Covers:
1. Giving all 4 mod items (`mendesite`, `scripting_disk`, `scripting_drive`, `part_terminal_scripting`) with explicit chat assertions
2. Clearing inventory, placing all 3 blocks at open-air `y=100`, running `loot give @p mine <x> 100 0` + `assert_inventory` (`min: 1`) for all 3 blocks
3. Running `/testscript` (`testscript => 10`) and `/iscript typings` (`integratedscripting.d.ts`)
4. Full `/iscript new`/`set`/`eval`/`log`/`status`/`del` lifecycle including array argument `[1, 2, 3, 4]` and stdout log capture (`stdout(1): [len=4]`)
5. `/iscript exec JSON.parse('{"a":7}').a + idContext.ops.arithmeticModulus(10, 3)` (`exec => 8`)
6. Forbidden log patterns for load failures, panics, and `invalid data file.*integratedscripting`

## Known Gaps & Honest Parity Estimate (~66%)
- **GraalJS replaced by clean-room Rust JS-subset interpreter** (`mod/src/js.rs`): lacks classes, `try`/`catch`, regex literals, `async`/`await`, closures mutating outer locals, and `Proxy`/prototypes.
- **No IntegratedDynamics dependency in standalone Horizon**: `ScriptVariableFacade`, Variable Card binding, Display Panel rendering, `data/integrateddynamics/tags/item/parts.json`, all 5 upstream recipes (`integrateddynamics:*` ingredients / `drying_basin` types), and all 8 upstream advancements (parent `integrateddynamics:network_foundations/variables` or `cyclopscore`/`integrateddynamics` custom triggers) are deferred.
- **No IDE/drive GUI screens**: replaced by direct right-click disk insert/extract/break recovery (with `pop_resource` drop fallback) on `scripting_drive` and right-click status + `/iscript` commands on `part_terminal_scripting`.
- **No live OS `WatchService` hot-reload**: world files and dirty `.stdout`/`.stderr` logs persist in `<world>/integratedscripting/` on `server_started` / `world_saved` / `WorldCloseFinal`.
