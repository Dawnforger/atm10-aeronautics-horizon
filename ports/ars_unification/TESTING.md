# Testing — Ars Unification

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12, 0 warnings) |
| 2 | Horizon SDK `FakeHost` + recipe parser + `#tag` expansion + unification tests (`mod/`) | Integration | PASS (12/12, 0 warnings) |
| 3 | Content build (`tools/build_content.py`, `PERMISSIVE_EXTRACT`) | Assets | PASS (3 lang files: `en_us`, `pt_br`, `zh_cn`, byte-identical to jar; `NOTICE` bundled) |
| 4 | `scaffold/texture_audit.py ars_unification` | Textures | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/ars_unification.hmod`, 34,406 bytes, 12 entries incl. `NOTICE`, portable, SHA-256 `5085059e0aa6e1fd9fe542b6266f8833edecd0b96f8392ad364b2a9cb0ab7873`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending_reverify (expanded `tests/headless_spec.json`; paused on `@verifier` `run-leases` exit=78 blocker `#383`) |

## Verified Mechanics (Bytecode-Audited vs `ars_unification-1.2.23.jar`)
- All 16 upstream processors, default priorities, `-1` disable semantics, source mod IDs, source recipe types, and `not_enough_glyphs` press gating matching `Config.java` and `ArsUnification.java` bytecode.
- Bytecode-fixed filters:
  - `AE2InscriberProcesser` (crush): does NOT check `processType == INSCRIBE`; requires empty top & bottom and non-empty middle.
  - `AE2CircuitPrintingProcesser` (press): requires `INSCRIBE`, **single** allowed press in **top** slot, **empty bottom** slot, non-empty middle, and `result != top_press`.
  - `OccultismCrusherProcessor`: `min_tier`, `max_tier`, `ignore_crushing_multiplier`, and **truncating** `(int)(count * mult)` output scaling (Java `f2i`).
  - `FarmersDelightCuttingBoardProcessor`: enforces `ingredients.len() == 1`.
  - `ImmersiveEngineeringSawmillProcessor`: parses `secondaries` plus `strippingSecondaries`/`secondaryStripping`.
  - `ModernIndustrializationCuttingMachineProcessor`: ignores `modern_industrialization:lubricant`.
  - `IntegratedDynamicsSqueezerProcessor`: rejects fluid outputs and switches between `mechanical_squeezer` (default) and `squeezer`.
- Live `#tag` / `{"tag": "..."}` expansion wired in `mod/src/parser.rs` + `mod/src/game.rs` via `Host::tags()` + `ItemKey::id(host)` (for both source recipes and existing target recipe deduplication).
- Adaptive FIFO `RecipeCache` (initial capacity 8, 32-bit `ticks_above_size` sliding window matching Java `int` + `Integer.bitCount >= 16`), `ItemCollection`, deterministic/probabilistic `roll_outputs`, and `process_batch`.
- Registers `ars_unification:cut` and `ars_unification:press` recipe types and raw serializers via `Registrar`, and syncs them via `datapack_sync`.
- Commands (all `<name:kind>`; `lookup`/`simulate` accept `CommandArgumentValue::Id`, `String`, and non-tag `ResourceOrTag`):
  `/ars_unification status | config | processors | processor <key:word> <priority:integer> | tier <tier:integer> | mechanical <enabled:boolean> | exclude <pattern:text> | exceptions | exceptions clear | cache [clear] | preview <kind:word> <aoe:number> <pierce:integer> | unify | recipes | lookup <kind:word> <item:id> | simulate <kind:word> <item:id> <count:integer>`.

## Known Horizon 0342a42 Gaps
- No Ars Nouveau / Not Enough Glyphs / Ars Technica mods or Java Mixin spell-effect hooks for `EffectCutMixin`, `EffectFlattenMixin`, `AbstractEffectMixin`, `AbstractSpellPartMixin`, or `AUArsTechnicaCompat`.
- `data_pack_files` runs before new pack recipes are built, so dynamically unified recipes live in `ModState` + `RecipeCache` rather than being injected back into `RecipeManager` during the same reload pass.
- `MIProcessor` / `OritechProcessor` fluid-input alternative matching flattens `fluid_inputs` into one list.
- JEI/EMI viewer plugins omitted (no JEI/EMI mods).
