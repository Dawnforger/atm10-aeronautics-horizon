# Testing — Living Things (`livingthings`)

- **Horizon Pin:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`, API `0.2`)
- **Asset Policy:** `ARR_USE_JAR` (CC BY-NC-ND 4.0 — zero upstream textures/models/sounds/lang/patchouli copied into `mod/` or `.hmod`; verified via `[[jar]]` layer)
- **Declared Blocks:** `1` (`livingthings:ostrich_nest`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 11 passed, 0 failed |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 6 passed, 0 failed |
| 3 | Content generator (`tools/build_content.py`) | Data | PASS — 21 entities, 1 block, 37 items, 18 recipes, 18 recipe advancements, 54 tags, 23 MC 26.4.1 loot tables |
| 4 | Texture audit (`scaffold/texture_audit.py livingthings`) | Assets | PASS — `tex=100% ok=True blk=1/1 itm=38/38 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS — `livingthings.hmod` (99,696 bytes, 218 entries, `portable`, `jar verified`, SHA-256 `758f12c10aa7eeef8792e28c94b753d65d33c74b34d2a7054390e2a85135858a`) |
| 6 | Headless `horizon-client --headless --control` | Live | Pending `@verifier` run (35-step `tests/headless_spec.json` at open-air `y=100` ready) |

## Deep Audit Fixes Applied
1. **All 23 loot tables migrated to strict MC 26.4.1 schema (`lt_bad=0`):**
   - Previously `seahorse.json` was skipped as invalid (`rolls: {min, max}` without `type`); all tables now use `modifier`, `type`, singular `condition`, typed `uniform` rolls/counts, `minecraft:tool/can_silk_touch`, and `minecraft:flags` + `direct_attacker` `#minecraft:smelts_loot`.
   - Fixed 7 upstream loot quantity/looting mismatches: `koala`, `owl`, `peacock`, `raccoon`, `mantaray`, `snail`, and `shroomie` (plus shipped `shroomie_red` & `shroomie_brown` tables).
2. **Added all 18 missing recipe advancements** (`data/livingthings/advancement/recipes/*.json`) in MC 26.4.1 `"recipes"` plural schema (`adv_bad=0`).
3. **Added all 43 missing tags** (54 total: 36 `livingthings` + 9 `c` + 9 `minecraft`, matching upstream jar; optional foreign refs marked `"required": false`, `tag_bad=0`).
4. **Live natural biome spawning via `Hooks::potential_spawns`:** All 24 upstream biome spawn rules across 18 species (`creature`, `water_creature`, `water_ambient`), removing dead NeoForge `biome_modifier`/`structure_modifier` files.
5. **Ancient Blaze combat parity via `Hooks::living_incoming_damage` + `entity_join_level`/`entity_leave_level` + `server_tick`:** 200-tick charging invulnerability, 6-hit player-reflected large fireball shield, 25% non-direct projectile deflection, bypass-invulnerability check (fixed during testing so `out_of_world`/`generic_kill` are never deflected), and `ItemDrop::UNLIMITED_LIFETIME` on `ancient_helmet`.
6. **Nether Knight named weapon loadouts & drops:** `Hooks::finalize_spawn` equips 50/50 mainhand/offhand named enchanted Netherite sword & axe (incl. 1/1000 `"Buecher_wurm's Butter Knife"` and `"Buecher_wurm's War Axe"`); `Hooks::living_drops` drops each at 15% with `500..1000` damage.
7. **Shroomie 50/50 red/brown mushroom drops** via `Hooks::living_drops`.
8. **Entity & creative tab fixes:** Added `follow_range: 64.0` to `baby_ender_dragon`; fixed latent `build_content.py` regression overwriting creative tab title to raw key instead of `"Living Things"`.
