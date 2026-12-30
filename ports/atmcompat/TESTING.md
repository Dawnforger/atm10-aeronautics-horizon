# Testing — ATM: Compat (`atmcompat`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14 passed, 0 failed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` / unit tests (`mod/`) | Integration | PASS (13 passed, 0 failed, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (`blocks=1 items=6 creative_tabs=1 loot_tables=1 tags=1 textures=8 models=18 blockstates=1 items_defs=7 lang=1 atlas=1`) |
| 4 | Texture audit (`scaffold/texture_audit.py atmcompat`) | Static | PASS (`tex=100% ok=True blk=1/1 itm=7/7 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`atmcompat.hmod`, 39,193 bytes, 53 entries, SHA-256 `a76a86016c291da86f0b9ce5626311baa3f02d080867d56f3a2173420b4f4d84`, portable native-1/0342a42) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | Pending `@verifier` re-run (`tests/headless_spec.json` updated to open-air `y=100`, all 7 items, clamping, empty-air path, `loot give @p mine`, strict forbidden log patterns) |

## Verification Command

```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/atmcompat/check.sh
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py atmcompat
```

## Wave 4 Deep Audit Fixes

- **Upstream `en_us.json` display name parity**: Updated clean-room `en_us.json` and `rules.rs` to match exact upstream names (`Modial Capacitor`, `Vibranic Capacitor`, `Unobtained Capacitor`, `Modium Grinding Ball`).
- **Upstream `EnderIOItems` grinding ball rarity parity**: Changed all 3 grinding balls from synthetic `uncommon`/`rare`/`epic` to `common` (matching `DeferredRegister.Items.registerSimpleItem`). Verified capacitors match bytecode (`allthemodium`: `rare` 4.0x, `vibranium`: `epic` 5.0x, `unobtainium`: `epic` 6.0x + glint).
- **Source Jar hitbox parity**: Added `shapes` and `collision_shapes` (`[0.125, 0.0, 0.125]` to `[0.875, 0.9375, 0.875]`) matching the `[2,0,2]..[14,15,14]` jar frame geometry.
- **MC 26.4.1 schema & atlas**: Added `assets/minecraft/atlases/blocks.json` listing all 8 `atmcompat:*` textures (`type: "single"`). Normalized `data/atmcompat/loot_table/blocks/allthemodium_source_jar.json` to integer `"rolls": 1` (no `"bonus_rolls"`), removed legacy `"functions"` array and `"minecraft:copy_name"`, and switched to entry-level `"modifier": {"type": "minecraft:copy_components", "source": "block_entity", "include": ["minecraft:custom_name", "atmcompat:source_contents"]}`.
- **Asset policy (`ARR_USE_JAR`)**: Zero byte-identical upstream files in `mod/assets/` (`arr=0`), zero foreign namespaces (`allthemodium`, `enderio`, `ars_nouveau`), `namespaces = []`. Upstream jar assets live under the foreign `allthemodium:` namespace already owned by `ports/allthemodium/`, and the `atmcompat` jar is not staged in `~/.local/share/horizon/jars/`, so clean-room procedural 16×16 assets avoid cross-port collision.
- **Expanded tests**: Added logic tests for upstream display names, ID namespacing, `i32::MAX`/`i32::MIN`/zero delta clamping, comparator/fill monotonicity, and grinding ball chance clamping; added SDK tests for `register_commands`, invalid command arg types, `Long`/overflow/negative/missing BE NBT tags, and resolving all 7 item IDs on `FakeHost`.
- **Headless spec**: Moved placement to open-air `y=100`, verifies all 7 items, blockstate `fill=3`/`fill=8`, `cmp=11`, clamping (`999999` -> `100%`/`fill=11`, `-50` -> `0%`/`fill=0`), empty-air lookup, `loot give @p mine 0 100 0`, and strict forbidden log patterns (`recipes: invalid ingredient`, `invalid data file.*atmcompat`, `using the missing texture for atmcompat:`).
