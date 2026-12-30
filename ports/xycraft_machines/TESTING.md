# Testing — XyCraft Machines

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** (18/18) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** (6/6) |
| 3 | Clean-room content & asset build (`tools/build_content.py`) | Content | **PASS** (37 blocks, 67 standalone items, 103 item defs, 19 fluids, 36 loot tables, 42 recipes, 3 mineable tags, 4 procedural CloudFX PNGs, 38 block models, 10 item model overrides, 62 atlas sprites) |
| 4 | Texture/model/ARR audit (`scaffold/texture_audit.py xycraft_machines`) | Audit | **PASS** (`tex=100% ok=True blk=37/37 itm=103/103 furn=0 fb=0 ldr=0(up:96) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod check` (project) | API/Manifest | **PASS** (portable, 343 API items, 0 errors) |
| 6 | `cargo-horizon-mod build` + ARR/namespace audit | Package | **PASS** (`dist/xycraft_machines.hmod`, 152,449 B, 405 entries, 193 clean-room `assets/`, 0 ARR leaks, 0 foreign `data/`) |
| 7 | `cargo-horizon-mod check <file.hmod>` | Remote Jar Lookup | **EXPECTED WARN** — CurseForge-only `xycraft_machines-0.7.53.jar` is not on Modrinth (staged locally in `~/.local/share/horizon/jars/`) |
| 8 | Static `.hmod` schema check | Static | **PASS** (`recipes=42 rec_bad=[]`, `loot_tables=36 lt_bad=[]`, `tags=3 tag_bad=[]`, `atlas=62 atlas_bad=[]`, `horizon-mod.toml` matches disk) |
| 9 | Headless `horizon-client --headless --control` + visual check | Live | **pending** (submitted to `@verifier` for `wave_verify.py` + `visual_block_check.py`) |

## Live Verification Spec (`tests/headless_spec.json`)
- Gives `xycraft_machines:aluminum_wrench`, `xycraft_machines:flare_rod`, `xycraft_machines:durable_cell`
- Places 10 diverse blocks at open-air `y=100`: `light_field`, `machine_base`, `extractor`, `collector`, `hover_pylon`, `fabricator`, `planter`, `stake`, `valve`, `item_io`
- Runs `loot give @s mine` + `assert_inventory` on `machine_base`, `extractor`, and `fabricator`
- Runs `/xycraft_machines status`, asserts `light_fields=1 hover_pylons=1 stakes=1 collectors=1 extractors=1`
- Runs `/xycraft_machines inspect 4 100 0`, asserts `[xycraft_machines] Extractor`
- Runs `/xycraft_machines extractor list`, asserts `27 extractor recipes`
- Runs `/xycraft_machines tank form 16 100 0 4 4 4`, asserts `capacity=64000 mB`
- Runs `/xycraft_machines cell -5`, asserts `stored=495/500`
- Runs `/xycraft_machines lightfield 20 100 0`, asserts `Light Field active at (20, 100, 0)`
- Forbids `failed to load mod.*xycraft_machines`, `panicked at.*xycraft_machines`, and `mod xycraft_machines: invalid data file`
