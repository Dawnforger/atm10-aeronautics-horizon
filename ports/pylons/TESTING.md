# Testing Report: Pylons (`pylons`)

- **Port ID:** `pylons`
- **Source Jar:** `pylons-1.21.1-5.4.2.jar` (All Rights Reserved -> `ARR_USE_JAR`)
- **Horizon Target:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Status:** `check_passed` (native build deferred to orchestrator wave build)
- **Parity Estimate:** `88%`

## Verification Run (`bash ports/pylons/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic/`):** `10/10 passed`
   - ID normalization & validation
   - Pylon & filter catalog matching upstream 5.4.2
   - Default `PylonConfig` values matching `ConfigManager$ServerConfig`
   - `PylonRange` cycling & radius math (`[1,3,5]` chunks, `[3,5,7,9]` blocks)
   - Chunk coordinate bounds & expulsion safe destination calculation
   - Expulsion whitelist, OP bypass, and allowed-dimension checks
   - Potion filter extract/combine/deny-override/minimum-duration/potency-cap & codec roundtrip
   - Interdiction mob filter (natural + forced), redstone disable, and Lifeless Filter (25x25 natural only)
   - Protection owner-only block/mob protection, Infusion single-chunkload-per-player & max-potency merge, Harvester scan positions/hoe/dye/crop rules
   - Explosion protection config check

2. **FakeHost SDK Tests (`mod/src/lib.rs`):** `5/5 passed`
   - Registration of all 5 pylon blocks/block-entities/containers and `potion_filter` item part on `FakeHost`
   - Typed command placeholder verification (`<x:integer>`, `<block:id>`, `<mob:id>`, `<effect:id>`, etc.)
   - `PylonRecord` NBT encode/decode roundtrip
   - Potion filter NBT roundtrip and `State` spawn-blocking check
   - `register_commands` + `Protection Pylon` end-to-end query on `FakeHost`

3. **Content Build (`tools/build_content.py`):** passed
   - Generated clean-room data: 5 blocks, 5 items, 1 creative tab, 13 crafting recipes, 2 vanilla harvesting recipes (`nether_wart`, `sweet_berry_bush`), 5 loot tables, 1 `minecraft:mineable/pickaxe` tag, 10 MC 26.4.1 item model pointers.
   - Zero foreign namespaces (`create` removed), zero upstream ARR assets copied.
   - Client-only `[[jar]]` wired in `mod/horizon-mod.toml` taking `["assets/pylons"]`.

4. **Pack & Check (`cargo-horizon-mod build` + `check`):** passed
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/pylons.hmod` (52,476 bytes, SHA-256 `fe0fed02e98fac5a2f5f1e6ece00a3bcc6327855ed2b39e82a6a0effa65d492a`)
   - Native library built: `libpylons.so`
   - `jar pylons 5.4.2 (d3d2fa3e54cb): verified`
   - Nightly compatibility: `portable`
   - ARR archive audit: `0` forbidden `.png`/`.ogg`/`.wav`/`lang`/`models`/`blockstates`/`data/create/` entries.

## Headless Test Spec

Updated [tests/headless_spec.json](file:///home/dawn/Documents/Claude/atm10a-horizon-ports/ports/pylons/tests/headless_spec.json) with live assertions for `/pylons info`, giving `pylons:expulsion_pylon` and `pylons:potion_filter`, placing `pylons:protection_pylon`, and running `/pylons list`. Live execution pending orchestrator wave-level `native-build`.
