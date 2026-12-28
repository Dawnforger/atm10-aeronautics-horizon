# Testing — Mahou Tsukai (`mahoutsukai`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (11/11)** — mana clamping/caps, regen (hunger/geas/William), sleep recovery, `mana_up_counter`, circuits & priority drain, all 51 order-independent 3-catalyst circle recipes (bugfixed sorted matching), weapon scaling (Morgan/Clarent/Kodoku/Strengthening), Damage Exchange, Mystic Staff scaling, boundaries/enclosure ring/drain-life math, world state cycle & removal |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS (7/7)** — registration on `FakeHost`, command registration & argument syntax check, command execution mutations (`addmaxmahou`, `addmahou`, `mahoukodoku`, `mahoucancel`, `mahouset morgan`), circuit spend & catalyst transmutation, sleep recovery one-shot per sleep, active boundary tick drain & collapse, state removal cleanup |
| 3 | Content build (`tools/build_content.py`) | Content | **PASS** — `blocks=61 items=82 effects=33 entities=4 recipes=32 loot_tables=6 tags=7`; client-only `[[jar]]` layer wired (`ARR_USE_JAR`) |
| 4 | `cargo-horizon-mod build` + `check --uses` | Package | **PASS** — built `libmahoutsukai.so` & `dist/mahoutsukai.hmod` (322 entries, 0 `.png`/`.ogg`/`.wav`/`/lang/` ARR leaks); 482 API items used; `Nightly compatibility: portable` |
| 5 | `cargo-horizon-mod check <hmod>` (Modrinth) | Registry | **NOTE (CurseForge-only jar)** — remote Modrinth SHA-512 lookup returns `not found by SHA-512`; `check.sh` verifies locally staged `~/.local/share/horizon/jars/32d4e76e...jar` matches exact SHA-512 |
| 6 | Headless `horizon-client --headless --control` | Live | **pending_wave_native_build** — `tests/headless_spec.json` updated with real item/block/command assertions (`dagger`, `scroll_boundary_drain_life`, `mana_circuit`, `mahoujin`, `addmaxmahou`, `addmahou`, `mahoukodoku`, `mahoustatus`, `mahoucancel`); awaiting orchestrator wave-level `native-build` |

## Run Locally
```bash
bash ports/mahoutsukai/check.sh
```
