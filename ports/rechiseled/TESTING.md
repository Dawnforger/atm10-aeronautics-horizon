# Testing — Rechiseled

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12: catalog counts 44/708/3627, vanilla+rechiseled lookup, same-worth & slab/block fixed-point math, remainders & max-stack cap, cross-family refusal, variant cycling & wrap, connecting fallback, state encode/decode round-trip, 3x3 face flood-fill & sneak single-block, human name formatting, preserved properties) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4: registration on FakeHost, typed `<target:id>` command specs, `/rechiseled info` & `/rechiseled families` dispatch, oak planks menu layout & page clamping) |
| 3 | Content build (`tools/build_content.py`) | Data | PASS (ARR_USE_JAR: `[[jar]]` client-only `take = ["assets/rechiseled", "assets/minecraft/atlases"]`; 3,627 blocks [1,185 full / 24 pillar / 1,209 slab / 1,209 stairs], 1 chisel item, 1 creative tab, 1 recipe in 26.4.1 format, 3,627 loot tables converted to `match_block` + `modifier`, 271 tags, 3,628 clean-room `assets/rechiseled/items/*.json` pointer files, 0 upstream assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/rechiseled.hmod`, native-1 pinned to `0342a42`, `jar rechiseled 1.2.6` verified, portable nightly compatibility) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (`tests/headless_spec.json` checks chisel give, full/double-slab/glowstone block placement, `/rechiseled info`, `/rechiseled families`, `/rechiseled convert` 8 blocks -> 16 slabs, `/rechiseled cycle`) |
