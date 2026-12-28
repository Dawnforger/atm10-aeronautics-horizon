# Testing — IntegratedScripting (`integratedscripting`)

## Automated Verification (`check.sh`)

Run:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/integratedscripting/check.sh
```

Latest result (**PASS**, exit 0):
- **1/4 Pure-Rust Logic Tests (`tests/logic`):** `18 passed; 0 failed` (0 warnings)
  - ID & `ContainerTerminalScripting.VALID_MEMBER_NAME` validation
  - Script path validation (traversal rejection, `.js`/`.cjs`/`.mjs`) & default filename generator (`script0.js`, ...)
  - `SandboxConfig` matching `GeneralConfig` defaults (`statement_limit = 16_384`, `max_log_lines = 2_096`, all host/IO/process/thread flags `false`)
  - Bounded `.stdout`/`.stderr` `ScriptLogBuffer` truncation
  - `ScriptingData` monotonic disk ID generation, CRUD, dirty/deleted tracking, and log cleanup
  - `ScriptingNetwork` refcounted active disk tracking across multiple drives
  - `ScriptBinding` validation & tooltip formatting
  - `markup_line` syntax highlighter & `generate_typescript_typings` (`integratedscripting.d.ts`)
  - Disk tooltip formatting (`ID: <n>`, `Bytes: <n>`)
  - Clean-room JS engine: constants/arithmetic/strings, named & arrow functions + `.filter/.map/.reduce`, `for`/`while` loops, `statement_limit` infinite-loop guard, `idContext.ops.*` + item/block methods, `console.log`/`console.error`, `JSON.stringify`/`Math.*`, and upstream `CommandTestScript` `testFunction` returning `10`
- **2/4 FakeHost SDK Tests (`mod`):** `7 passed; 0 failed` (0 warnings)
  - `registers_cleanly_on_fake_host`
  - `command_testscript_returns_10`
  - `command_script_lifecycle_and_eval` (`new`/`set`/`get`/`eval`/`list`/`status`/`del`)
  - `command_exec_and_typings`
  - `unknown_command_returns_none`
  - `run_invocation_bridges_parsed_horizon_command` (`CommandInvocation` with typed `:integer`/`:string`/`:text` args)
  - `command_usage_list_is_nonempty_and_valid`
- **3/4 Content Build (`tools/build_content.py`):**
  - `[PERMISSIVE] data={'copied': 4, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0} assets=56 models_fixed=5 licenses=['UPSTREAM-LICENSE-graal.txt']`
  - Generated 26.4.1 `assets/integratedscripting/items/*.json`, `data/integratedscripting/horizon/block/*.json`, `data/integratedscripting/horizon/item/scripting_disk.json`, `data/integratedscripting/horizon/creative_tab/integratedscripting.json`, and `loot_table/blocks/part_terminal_scripting.json`.
  - Remapped `cyclopscore:item/flat` → `minecraft:item/generated`, `integrateddynamics:block/part` → `minecraft:block/block`, `block/andesite` → `minecraft:block/andesite`, stripped NeoForge-only `render_type`.
- **4/4 Pack & Check `.hmod`:**
  - Built portable `dist/integratedscripting.hmod` (100,039 bytes, SHA-256 `b40dd98f9e4cb077559f14dd1659856bc4893509c819df50cc0bf1575af3cca6`)
  - Compiled `libintegratedscripting.so` cleanly against Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`

## Headless Live Test Spec

`tests/headless_spec.json` is prepared for the wave-level `horizon-launcher native-build` + headless runner pass. It verifies:
1. Giving all 4 mod items (`mendesite`, `scripting_disk`, `scripting_drive`, `part_terminal_scripting`)
2. Placing all 3 blocks with state properties (`scripting_drive[facing=north]`, `part_terminal_scripting[facing=south]`)
3. Running `/testscript` and asserting `testscript => 10`
4. Creating, saving, evaluating (`triple 14 => 42`), and checking status (`scripts=1`) via `/iscript`
5. Zero mod load failures or panics in logs

## Known Gaps & Parity Estimate (~58%)

- **GraalJS replaced by clean-room Rust JS-subset interpreter** (`mod/src/js.rs`): lacks classes, `try`/`catch`, regex literals, `async`/`await`, closures mutating outer locals, and `Proxy`/prototypes.
- **No IntegratedDynamics dependency in standalone Horizon**: `ScriptVariableFacade`, Variable Card binding, Display Panel rendering, `data/integrateddynamics/tags/item/parts.json`, all 5 upstream recipes (`integrateddynamics:*` ingredients / `drying_basin` types), and custom advancement triggers are deferred.
- **No IDE/drive GUI screens**: replaced by direct right-click disk insert/extract/break recovery on `scripting_drive` and right-click status + `/iscript` commands on `part_terminal_scripting`.
- **No live OS `WatchService` hot-reload**: world files persist in `<world>/integratedscripting/` (`disks/<id>/<path>`, `.stdout`/`.stderr`, `integratedscripting.d.ts`, `state.txt`) on `server_started` / `world_saved` / `WorldCloseFinal`.
