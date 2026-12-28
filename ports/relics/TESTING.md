# Testing Report: Relics (`relics`)

- **Horizon target:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, `api = "0.2"`, `native-1`)
- **Asset policy:** `ARR_USE_JAR` (100% clean-room Rust + procedural assets; zero upstream ARR files copied)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/relics.hmod` (62,171 bytes, SHA-256 `761c64f0606e2e30458afcd11339ffcb87bde1a012f20e647edd4a0ce0cb8aba`)

## Checks Run

1. **Pure-Rust logic tests (`tests/logic/`):** `15 passed; 0 failed`
   - All 7 scaling models (`Additive`, `ExponentialDecay`, `ExponentialSaturation`, `Exponential`, `Logarithmic`, `MultiplicativeBase`, `Radical`) + inverse round-trips
   - Catalog integrity: 20 relics, 5 misc/food items, 10 mob effect kinds, unique valid resource IDs
   - Exact cumulative leveling XP curve (`initial_cost=100`, `step=100`) and max-level clamping
   - Ability upgrade, reset point refund, deterministic stat reroll, quality `0..=10`
   - Compact component codec (`v1|...`) round-trip across all 20 relics
   - Chest loot pool matching (`Bastion`, `TheEnd`, `Aquatic`, `Wildcard`, etc.)
   - Exact food values (`raw_meatball`: 3/0.3, `cooked_meatball`: 8/0.8) and gameplay math bounds
   - `/relics` command action verbs (`set`, `add`, `remove`)
2. **Horizon `FakeHost` SDK tests (`mod/`):** `7 passed; 0 failed`
   - Clean registration & command count match
   - `/relics list` returns all 20 relics
   - Console refusal on player-only subcommands
   - Non-`/relics` command passthrough (`Flow::Continue` / `None`)
   - `RelicState` component tag round-trip
   - Cached `ActiveRelics` damage/heal/jump calculations
   - Typed placeholder audit (`<relic:id>`, `<amount:integer>`)
3. **Content generation (`tools/build_content.py`):**
   - `25` items (`20` relics + `5` misc/food) in `data/relics/horizon/item/`
   - `5` recipes in Horizon 26.4.1 format (string ingredients; smelting, smoking, campfire cooking, 2 shapeless)
   - `4` item tags (`relics:item/relic`, `minecraft:meat`, `minecraft:wolf_food`, `minecraft:piglin_loved`)
   - `25` clean-room procedural 16×16 RGBA PNG icons, item models, `assets/relics/items/*.json`, and `assets/relics/lang/en_us.json`
4. **Package & check (`cargo-horizon-mod build` + `check`):** `PASS`
   - Nightly compatibility: **portable**
   - `117` files inside `.hmod`
   - `data/` namespaces: `['minecraft', 'relics']` (zero foreign namespaces)
   - `assets/` namespaces: `['relics']`
   - Zero compiler warnings
5. **Headless live test (`tests/headless_spec.json`):**
   - Ready with live probes for `/relics list`, `/relics give relics:leafy_mantle`, `/relics info`, `/relics level set 5`, `/relics experience add 1000`, `/relics reroll`, `/relics reset`, and `/give` of `cooked_meatball` & `relic_experience_bottle`.
   - Deferred to orchestrator wave-level `horizon-launcher native-build`.
