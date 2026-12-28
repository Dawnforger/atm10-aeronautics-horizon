# Testing Summary: `refurbished_furniture`

- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/refurbished_furniture-neoforge-1.21.1-1.0.22.jar`
- **SHA-512:** `fde4f40a3a6439c43df1f522a92a1bd16e4a175966d17efe9dea425d42f7906e7ed7771fd84182b1fd7f3bb86ecd6b969fdca3c4aca4719597e4832e75ae2511`
- **Target:** Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Mode:** `native` (`portable`, zero `features = ["testing"]` in `[dependencies]`)
- **Asset Handling:** `ASSETS_LICENSE_refurbished_furniture` is `(c)2024 MrCrayfish. All Rights Reserved` (while `LICENSE_refurbished_furniture` is MIT). Zero textures/models/sounds/lang/media files are copied into `mod/assets/` or `.hmod`; they are layered from the player's local jar via `[[jar]]` `take = ["assets/refurbished_furniture"]`.

## Automated Checks (`bash ports/refurbished_furniture/check.sh`)

| Stage | Result | Details |
|---|---|---|
| 1/4 Pure-Rust logic tests (`tests/logic/`) | **11/11 passed** | Upstream `Config$Server` constants, food stats from `ModItems` bytecode, block classifiers & slot counts, electricity BFS/fuel/overload/degree/radius/lightswitch gating, recipe JSON parsers, recycle bin XP cap, cutting board slicing/combining, processing slots, mail system limits & banned items, fluid tanks, seating, trampoline bounce velocity cap, TV channels & thunderstorm loss. |
| 2/4 `FakeHost` SDK tests (`mod/src/lib.rs`) | **5/5 passed** | All 449 blocks & 23 standalone items accounted for, zero duplicate block attachments across 7 mutually exclusive groups, `/rf status`, `/rf power`, `/rf link`, `/rf mail`, `/rf fluid`, `/rf recycle`. |
| 3/4 Content generation (`tools/build_content.py`) | **OK** | 449 Horizon block declarations (real vanilla block IDs for `sounds`), 23 standalone item declarations, 1 creative tab, 1,200 normalized data files (204 vanilla crafting recipes converted to 26.4.1 string ingredients, 449 loot tables normalized, `minecraft`/`c` tags, damage type), 0 invalid JSON, 0 foreign compat namespaces, 0 ARR media files. |
| 4/4 Build & API check (`cargo-horizon-mod`) | **OK** | Built `refurbished_furniture.hmod` (2,152 entries, 0 ARR media files) and `librefurbished_furniture.so` (`Nightly compatibility: portable`, 482 API items verified on both native and `wasm32-unknown-unknown`). Copied to `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/refurbished_furniture.hmod`. |

## Headless Live Verification

- Spec prepared: [`tests/headless_spec.json`](tests/headless_spec.json) (verifies `/rf status` reports `449 blocks`, `/rf recipes refurbished_furniture:workbench_constructing` reports `444`, gives `wrench` & `cheese_toastie`, places `light_electricity_generator`, `white_lamp`, `oak_chair`, verifies `/rf power` reports `radius=80`, checks forbidden log patterns including `Part is attached twice` and `unregistered serializer`).
- Status: `pending_wave_native_build` (awaiting orchestrator wave-level `horizon-launcher native-build`).
