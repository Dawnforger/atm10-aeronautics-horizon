# Testing — Luminax (`luminax`)

- **Mode:** `native` | **Asset policy:** `PERMISSIVE_EXTRACT` (LGPLv3, upstream author: Satherov)
- **Target Horizon build:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, API `0.2`, compatibility: `portable`)
- **Packaged artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/luminax.hmod` (636,269 bytes, SHA-256 `0f23e22cde822d27cddfe5a984b5fc01741edf996ee5e1f833792deac4d8ea4b`)

## Parity Breakdown (vs `luminax-1.3.1_neoforge_1.21.1.jar`)

| Upstream feature | Port status |
| --- | --- |
| 16 color families in exact `LuminaxRegistry` order | Done (`white`..`pink`) |
| 192 blocks & block items (6 bright + 6 dim shapes per color) | Done (`data/luminax/horizon/block/*.json`, exact vanilla templates) |
| Bright light level 15 / dim light level 0 | Done (`properties.light = 15` on bright, `0` on dim) |
| Unshaded fullbright `no_shade_*` models (`neoforge_data`) | Done (Horizon 0342a42 natively parses `neoforge_data`) |
| MC 26.4.1 item model definitions | Done (192 `assets/luminax/items/*.json`) |
| Creative tab (`luminax:luminax`, icon `white_luminax_block`) | Done (192 items in exact `BlockSet` order) |
| Loot tables (192, preserving upstream 1.3.1 slab drop behavior) | Done (`data/luminax/loot_table/blocks/*.json`) |
| Recipes (192 + 32 tint recipes relocated from `minecraft:` to `luminax:`) | Done (bare-string 26.4.1 ingredients) |
| Recipe unlock advancements (192 + 32 tint rewritten to `luminax:tint_*`) | Done |
| Mod tags (24), merged vanilla tags (9 incl. `mineable/pickaxe`), `#c:` dye/dust tags (17) | Done |
| `en_us.json` localization (193 keys) | Done |
| Native inspection commands (`/luminax info`, `list [color]`, `block <id>`) | Done |

## Automated Results

1. **Pure-Rust logic tests** (`tests/logic`): **8 passed, 0 failed**
   - Identifier validation & `MOD_ID`
   - Exact 192-block catalog ordering & uniqueness
   - Light levels (15 bright / 0 dim), vanilla templates, 20-tick stone button duration
   - Pickaxe mineability (buttons excluded matching upstream), family tags, recipe output counts, 12 mod tags
   - `parse_block_id` roundtrip for all 192 blocks & invalid input rejection
   - Tint recipe tier preservation & dye tag generation
   - Color listing & command parsing
   - Info/block formatting helpers
2. **Horizon SDK `FakeHost` tests** (`mod`): **5 passed, 0 failed**
   - Clean registration via `testing::with_mods` + `PhaseOwner::scope(ModPhase::World)`
   - `register_commands` registers 4 usages
   - `run_mod_command` dispatches `luminax list` and `luminax list cyan` with `Flow::Cancel` and passes foreign commands with `Flow::Continue`
   - `execute_command` info/list formatting with full, partial, and invalid inputs
   - `execute_command` block formatting for bright block, dim button, and non-Luminax id
3. **Content build** (`tools/build_content.py`):
   - `assets=896` (incl. 192 generated `items/*.json`), `items=192`, `data={'copied': 408, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`
   - `recipes={'luminax_recipes': 192, 'tint_recipes': 32, 'tint_advancements': 32, 'minecraft_tags': 9}`, `common_tags=17`
   - Zero `neoforge:conditions`, zero `block_state_property`, zero polluted `minecraft:recipe/` or `minecraft:advancement/` entries
   - Note: source jar contains no `LICENSE`/`NOTICE` file; attribution recorded in `NOTICE` and `horizon-mod.toml` (LGPLv3).
4. **`.hmod` pack, check & integrity audit**:
   - `bash ports/luminax/check.sh` exited `0` (`libluminax.so` + `luminax.hmod` built cleanly, `Nightly compatibility: portable`)
   - Verified `features = ["testing"]` is strictly in `[dev-dependencies]` only
   - Verified `assets/luminax/models/block/no_shade_block.json` retains `shade: false` and `neoforge_data: { block_light: 15, sky_light: 15 }`
   - `cargo-horizon-mod horizon-mod check` inside `mod/` exited `0` with 0 warnings from `luminax`

## Headless Live Verification

- `tests/headless_spec.json` checks:
  - `/luminax info` -> `loaded=192/192`
  - `/luminax block luminax:white_luminax_block` -> `light=15`
  - `/luminax block luminax:dim_cyan_luminax_slab` -> `light=0`
  - `give @p luminax:white_luminax_block 4` -> inventory assertion
  - `setblock` bright full block & dim stairs -> block-state assertions
  - Forbidden log patterns for load errors, panics, and errors mentioning `luminax`
- Status: `pending_native_build` (per orchestrator instructions, `horizon-launcher native-build` is run at wave level).

## Known Gaps

- Horizon 0342a42 SDK `FakeHost` leaves `Host::block_state_id` unimplemented (`not implemented: Host::block_state_id`). Production `run_mod_command` calls `game::is_block_registered` (`host.block_state_id`), while unit tests exercise the command logic via a predicate closure. Live `loaded=192/192` verification is covered in `tests/headless_spec.json` for the wave-level native build.
- Upstream Luminax 1.3.1 does not add double-slab drop-2 loot logic (`white_luminax_slab.json` drops 1); preserved verbatim for upstream parity.
