# Testing Summary: `refurbished_furniture`

- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/refurbished_furniture-neoforge-1.21.1-1.0.22.jar`
- **SHA-512:** `fde4f40a3a6439c43df1f522a92a1bd16e4a175966d17efe9dea425d42f7906e7ed7771fd84182b1fd7f3bb86ecd6b969fdca3c4aca4719597e4832e75ae2511`
- **Target:** Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Mode:** `native` (`portable`, zero `features = ["testing"]` in `[dependencies]`)
- **Asset Handling (Split License):** `ARR_USE_JAR` per `@coordinator` #658 — `ASSETS_LICENSE_refurbished_furniture` is `(c)2024 MrCrayfish. All Rights Reserved` while `LICENSE_refurbished_furniture` is MIT. Zero upstream `.png`/`.ogg`/`.mcmeta`/`.ttf`/`.otf` media files are copied into `mod/assets/` or `.hmod`; raw assets layer via `[[jar]]` `take = ["assets/refurbished_furniture"]`. `NOTICE` is bundled at `.hmod` root for MIT code attribution. Only 470 MC 26.4.1 `items/*.json` model pointers, 13 clean-room vanilla-format model overrides (replacing `framework:open_model`), and `assets/minecraft/atlases/blocks.json` (`backpack/cabinet`) are emitted.

## Automated Checks (`bash ports/refurbished_furniture/check.sh`)

| Stage | Result | Details |
|---|---|---|
| 1/4 Pure-Rust logic tests (`tests/logic/`) | **15/15 passed** | Upstream `Config$Server` constants, food stats, block classifiers & slot counts, electricity BFS/fuel/overload/degree/radius/lightswitch gating/remove_node recompute, recipe JSON parsers, tag-aware workbench craft planning across multiple stacks, recycle bin XP cap, cutting board capacity/slicing/combining, processing slots, mail limits & banned items, fluid tanks, seating, trampoline bounce velocity cap, TV channels & thunderstorm loss, `active_state_property` mappings. |
| 2/4 `FakeHost` SDK tests (`mod/src/lib.rs`) | **7/7 passed** | All 449 blocks & 23 standalone items accounted for, zero duplicate block attachments across 7 mutually exclusive groups, `/rf status`, `/rf power`, `/rf link`, `/rf mail`, `/rf fluid`, `/rf recycle`, command error paths & literal non-shadowing, `active_state_property` coverage across all generators/devices. |
| 3/4 Content generation (`tools/build_content.py`) | **OK** | 449 Horizon block declarations (0 furnace/barrel/stonecutter templates; 391 exact `state_properties`, 45 `state_light` — build-time asserted against `state_properties ∪ template`), 23 standalone items, 1 creative tab, 13 clean-room model overrides (0 custom loaders), 1,902 normalized data files (449 MC 26.4.1 loot tables, 709 recipes incl. 204 flattened vanilla crafting recipes, 702 recipe-unlock advancements converted to plural `recipes`, `minecraft`/`c` tags, damage type), `NOTICE` copied into `mod/`, 0 foreign compat namespaces, 0 ARR media files. |
| 4/4 Build & API check (`cargo-horizon-mod`) | **OK** | Built `refurbished_furniture.hmod` (1,203,999 B, 2,869 entries, SHA-256 `57b5ffaf16256dc6d931a6375de6e4732b8ddb28ffaa1c66ea07f04b4218e0ea`, `NOTICE` bundled, 0 ARR media files, 0 custom loaders) and `librefurbished_furniture.so` (`portable`, 494 API items verified on native and `wasm32-unknown-unknown`). Synced to `dist/refurbished_furniture.hmod`. |

## Static Texture Audit (`scaffold/texture_audit.py refurbished_furniture`)

- `tex=100% ok=True blk=449/449 itm=470/470 furn=0 fb=0 ldr=0(up:13) mtex=0 arr=0`

## Headless Live Verification

- Spec updated: [`tests/headless_spec.json`](tests/headless_spec.json) — open-air `y=100` (solid `y=99` floor), 18 diverse blocks placed (generator, stove, fridge, microwave, toaster, lamp, chair, sofa, table, bath, crate, computer, frying_pan, stepping_stones, ceiling_fan, range_hood, workbench, trampoline), 5 immediate `loot give @p mine` assertions, `/rf status|power|link|recipes|mail|fluid|recycle` checks, forbids `recipes: invalid ingredient`, `invalid data file.*refurbished_furniture`, `using the missing texture for refurbished_furniture:`, `Part is attached twice`, `unregistered serializer`, `panicked at`.
- Status: `pending_reverification` (submitted to `@verifier` cc `@verifier-static`).
