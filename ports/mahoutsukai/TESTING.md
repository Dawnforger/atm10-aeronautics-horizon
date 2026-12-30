# Testing — Mahou Tsukai (`mahoutsukai`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (11/11)** — mana clamping/caps, regen (hunger/geas/William), sleep recovery, `mana_up_counter`, circuits & priority drain, all 51 order-independent 3-catalyst circle recipes, weapon scaling (Morgan/Clarent/Kodoku/Strengthening), Damage Exchange, Mystic Staff scaling, boundaries/enclosure ring/drain-life math, world state cycle & removal |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS (7/7)** — registration on `FakeHost`, command registration & argument syntax check, command execution mutations (`addmaxmahou`, `addmahou`, `mahoukodoku`, `mahoucancel`, `mahouset morgan`), circuit spend & catalyst transmutation, sleep recovery one-shot per sleep, active boundary tick drain & collapse, state removal cleanup |
| 3 | Content build (`tools/build_content.py`) | Content | **PASS** — `blocks=61 items=83 item_defs=89 effects=33 entities=4 recipes=32 loot_tables=6 tags=7`; MC 26.4.1 loot tables fixed (singular `condition`, int `rolls`, no `bonus_rolls`, `modifier` instead of `functions`); `black_fire` (`minecraft:poppy`, `item: false`, `occludes: false`, `black_fire_floor{0,1}` single-variant blockstate) & `mana_circuit_magitech` (`minecraft:iron_block`) clean-room blockstate overrides; `occludes: false` on all 60 non-full-cube blocks (no X-ray floor holes); `ITEM_MODEL_OVERRIDES` replacing `rhongomyniad` (`mtex=2` fix), `murky_bucket` (`neoforge:fluid_container`), and `builtin/entity` wrappers; creative tab duplicate `dagger` removed |
| 4 | `texture_audit.py mahoutsukai` | Static Asset | **PASS** — `tex=100% ok=True blk=61/61 itm=89/89 furn=0 fb=0 ldr=0(up:1) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` + ARR check | Package | **PASS** — `dist/mahoutsukai.hmod` (`126,227` B, `325` entries, SHA-256 `5e25121b2e379d2fdc005f0558f78c1547c6e5f92c66913d832d3c04387e887e`); 0 `.png`/`.ogg`/`.wav`/`/lang/` ARR leaks (`arr=0`); `Nightly compatibility: portable` |
| 6 | `cargo-horizon-mod check <hmod>` (Modrinth) | Registry | **NOTE (CurseForge-only jar)** — remote Modrinth SHA-512 lookup returns `not found by SHA-512`; `check.sh` verifies locally staged `~/.local/share/horizon/jars/32d4e76e...jar` matches exact SHA-512 |
| 7 | Headless `horizon-client --headless --control` | Live | **pending_verification** — `tests/headless_spec.json` upgraded to idempotent 150-step suite placing & asserting all 61 declared blocks at `y=100` over `y=99` netherrack floor, `loot give @p mine` + `assert_inventory` on `mana_circuit`, item assertions (`dagger`, `rhongomyniad`, `murky_bucket`, `scroll_boundary_drain_life`), idempotent commands (`maxmahou 1100`, `addmahou -200000`, `addmahou 600`, `getmahou`, `getmaxmahou`, `mahoukodoku 30`, `mahoustatus` matching `"/1100 | Kodoku 30"` to tolerate passive regen ticks, `mahoucancel`), and scoped forbidden log patterns (allowing benign pre-`[[jar]]` `mana_circuit_magitech` / `black_fire_floor[01]` model lines) |

## Run Locally
```bash
bash ports/mahoutsukai/check.sh
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py mahoutsukai
```
