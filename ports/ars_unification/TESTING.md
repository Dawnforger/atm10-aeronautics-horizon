# Testing — Ars Unification

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10, 0 warnings) |
| 2 | Horizon SDK `FakeHost` + recipe parser + unification tests (`mod/`) | Integration | PASS (10/10, 0 warnings) |
| 3 | Content build (`tools/build_content.py`, `PERMISSIVE_EXTRACT`) | Assets | PASS (3 lang files: `en_us`, `pt_br`, `zh_cn`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/ars_unification.hmod`, 31454 bytes, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaiting wave `native-build`) |

## Verified Mechanics
- All 16 upstream processors, default priorities, `-1` disable semantics, and `not_enough_glyphs` press gating matching `Config.java` bytecode.
- Bytecode-audited filters: MI Cutting Machine ignores `modern_industrialization:lubricant`, Occultism Crusher respects `min_tier`, `max_tier`, and `ignore_crushing_multiplier`, Integrated Dynamics rejects fluid outputs, AE2 separates crush vs circuit-printing press and blocks press duplication.
- Cross-mod JSON recipe parser (`mod/src/parser.rs`) wired to Horizon's `Host::loaded_mod_ids`, `Host::recipe_types`, and `Host::recipes_of_type` in `server_started` and `/ars_unification unify`.
- Registers `ars_unification:cut` and `ars_unification:press` recipe types and raw serializers via `Registrar`, and syncs them via `datapack_sync`.
- Adaptive FIFO `RecipeCache` (initial capacity 8, 16-bit congestion window growth), `ItemCollection`, deterministic/probabilistic `roll_outputs`, and `process_batch` matching `EffectCutMixin` / `EffectFlattenMixin` / `ItemUtil`.
- Commands: `/ars_unification status | processors | processor <key:word> <priority:integer> | tier <tier:integer> | exclude <pattern:text> | exceptions | cache [clear] | preview <kind:word> <aoe:number> <pierce:integer> | unify | recipes | lookup <kind:word> <item:id>`.

## Known Horizon 0342a42 Gaps
- No Ars Nouveau / Not Enough Glyphs / Ars Technica mods or Java Mixin spell-effect hooks for `EffectCutMixin`, `EffectFlattenMixin`, `AbstractEffectMixin`, `AbstractSpellPartMixin`, or `AUArsTechnicaCompat`.
- `data_pack_files` runs before new pack recipes are built, so dynamically unified recipes live in `ModState` + `RecipeCache` rather than being injected back into `RecipeManager` during the same reload pass.
- `parser.rs` extracts concrete item IDs only; `#tag` expansion via `Host::recipe_ingredient_item_keys` is not yet wired.
- JEI/EMI viewer plugins omitted (no JEI/EMI mods).
