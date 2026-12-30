# ATM10 Aeronautics → Horizon Parity & Texture Report

Updated: `2026-12-29 18:03 UTC` · Target: Horizon Nightly `nightly-2026-12-25-0342a42` (MC `26.4.1`).

## Combined Summary (All 173 Ported Mods)

| Metric | Value |
|---|---:|
| Total Ported Mods | **173** |
| Verifier `APPROVED` | **173 / 173** (100.0%) |
| Rejected / Pending | 0 rejected · 0 pending |
| **Combined Parity (Unweighted — Verified + Current)** | **75.01%** |
| **Combined Parity (Class-Weighted — Verified + Current)** | **59.79%** |
| **Combined Parity (Complexity-Weighted: classes + data/200)** | **59.94%** |
| Verified-Only Mean Parity (`APPROVED` mods) | 75.01% unweighted · 59.79% class-weighted |
| Texture Score (Audited: 173/173) | 99.97% all · 99.95% blocks/items mods (113) |
| Mods with ARR Byte-Identical Leaks | **0** |
| Mods using `minecraft:furnace`/`barrel`/`smoker`/`blast_furnace` Templates | 0 (0 with fallback risk) |

> **Note on Mekanism:** `mekanism.hmod` in `atm10a-live` is a third-party `26.3` Horizon registry mod (not one of these 173 ATM10A ports). It is excluded from the 173-mod roll-up.

## Per-Wave Rollup

| Wave | Description | Approved / Total | Combined Unweighted | Class-Weighted | Verified-Only | Mean Tex |
|---|---|---:|---:|---:|---:|---:|
| 1 | Content, Data-Driven & Micro Mods | 20 / 20 | 82.2% | 81.3% | 82.2% | 100.0% |
| 2 | Small/Medium Utility & Gameplay Mods | 8 / 8 | 87.1% | 80.9% | 87.1% | 100.0% |
| 3 | Tech, AE2, RS, Mekanism & Automation Addons | 48 / 48 | 71.6% | 65.3% | 71.6% | 100.0% |
| 4 | Magic, Ars, Apotheosis, ATM & World Mods | 31 / 31 | 74.2% | 68.8% | 74.2% | 99.8% |
| 5 | Major Storage, Decor, Macaw's & FTB Mods | 46 / 46 | 83.6% | 71.3% | 83.6% | 100.0% |
| 6 | Create Aeronautics Ecosystem & Mega-Mods | 20 / 20 | 52.8% | 45.3% | 52.8% | 100.0% |

## Per-Mod Table (Exact Porting Board Order)

| Wave | `port_id` | Classes | Audit | Parity | Tex | Furn/FB | Ldr (Up) | ARR | Headless | Notes |
|---:|---|---:|---|---:|---:|---:|---:|---:|---|---|
| 1 | `moogs_end_structures` | 0 | APPROVED | **98%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (5732c98bf3d1...fee96) and entry counts; dist/ |
| 1 | `moogs_soaring_structures` | 0 | APPROVED | **98%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (1460cbb932e8...9dca) and dist/moogs_soaring_s |
| 1 | `moogs_voyager_structures` | 0 | APPROVED | **96%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (80e9e4a6543e...0457) and dist/moogs_voyager_s |
| 1 | `nullscape` | 0 | APPROVED | **15%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (b35a9dfdc718...c8b44) and dist/nullscape.hmod |
| 1 | `structory_towers` | 0 | APPROVED | **56%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (d8a5602b82f4...9da8) and dist/structory_tower |
| 1 | `cleanswing` | 1 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (73b9ceb4e16d...61d2) and dist/cleanswing.hmod |
| 1 | `botanytrees` | 2 | APPROVED | **80%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (df2a3989987e...5335a) and dist/botanytrees.hm |
| 1 | `illagerwarship` | 2 | APPROVED | **98%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (b36be32e595b...8b88) and dist/illagerwarship. |
| 1 | `hellish_trials` | 3 | APPROVED | **97%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (1a8034fab1a8...529e) and dist/hellish_trials. |
| 1 | `fuelgoeshere` | 4 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (bbd0906d1314...c7e2) and dist/fuelgoeshere.hm |
| 1 | `hardenedarmadillos` | 4 | APPROVED | **97%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (a9215451dcbf...0efe, present in ~/.local/shar |
| 1 | `rechiseled_chipped` | 5 | APPROVED | **85%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (4cd04802d016...d4d0) and dist/rechiseled_chip |
| 1 | `refinedstorage_curios_integration` | 5 | APPROVED | **75%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (7cbf5101e2a4...f564) and dist/refinedstorage_ |
| 1 | `fireproofboats` | 8 | APPROVED | **82%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (9222f8abe4da...eff8) and dist/fireproofboats. |
| 1 | `botanypotsmystical` | 9 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (e328c7abc75c...7d3a) and dist/botanypotsmysti |
| 1 | `sussysniffers` | 9 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (a57445288a19...763c, present in ~/.local/shar |
| 1 | `blueflame` | 11 | APPROVED | **90%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (3e0aa7dec4fd...d9e7) and dist/blueflame.hmod  |
| 1 | `cobblegengalore` | 12 | APPROVED | **92%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (529af287a9cf...68e02) and dist/cobblegengalor |
| 1 | `luminax` | 14 | APPROVED | **98%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (310aa50a96c3...1203) and dist/luminax.hmod (6 |
| 1 | `aeinfinitybooster` | 15 | APPROVED | **48%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (3e09e02562d4...057ce) and dist/aeinfinityboos |
| 2 | `wits` | 3 | APPROVED | **98%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (8bf6da87a6fc...7ba1) and dist/wits.hmod (19,5 |
| 2 | `jumpboat` | 4 | APPROVED | **88%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (3f8d2d66a353...70ab) and dist/jumpboat.hmod ( |
| 2 | `attributefix` | 5 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (09e1ff6012d5...95ae) and dist/attributefix.hm |
| 2 | `simple_weather` | 13 | APPROVED | **90%** | 100% | 0/0 | 0 (0) | 0 | pass | Independently verified upstream jar SHA-512 (9c7d4480e442...f5a2) and dist/simple_weather. |
| 2 | `akashictome` | 17 | APPROVED | **90%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of AkashicTome-1.8-30.jar, dist/akashictome.hmod (39,613 B, 13 entries, 0 |
| 2 | `betteradvancements` | 36 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of BetterAdvancements-NeoForge-1.21.1-0.4.3.21.jar, dist/betteradvancemen |
| 2 | `simplemagnets` | 61 | APPROVED | **86%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of simplemagnets-1.1.12c-neoforge-mc1.21.jar, dist/simplemagnets.hmod (45 |
| 2 | `utilitarian` | 70 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of utilitarian-1.21.1-0.19.2.jar, dist/utilitarian.hmod (116,751 B, 257 e |
| 3 | `polyeng` | 10 | APPROVED | **80%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of polyeng-0.4.1.jar, dist/polyeng.hmod (28,448 B, 13 entries, 6 extracte |
| 3 | `mysticalcustomization` | 18 | APPROVED | **80%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of MysticalCustomization-1.21.1-6.0.2.jar, dist/mysticalcustomization.hmo |
| 3 | `rechiseledcreate` | 19 | APPROVED | **85%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of rechiseledcreate-1.1.1-neoforge-mc1.21.jar, dist/rechiseledcreate.hmod |
| 3 | `xycraft_override` | 19 | APPROVED | **85%** | 100% | 0/0 | 0 (2) | 0 | pass | Verified SHA-512 of xycraft_override-0.7.53.jar, dist/xycraft_override.hmod (238,140 B, 56 |
| 3 | `ae2ct` | 21 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of ae2ct-1.21.1-1.1.1.jar, dist/ae2ct.hmod (37,881 B, 9 entries, 0 ARR le |
| 3 | `enderrf` | 22 | APPROVED | **85%** | 100% | 0/0 | 0 (2) | 0 | pass | Verified dist/enderrf.hmod (68,468 B, 40 entries, MIT NOTICE preserved), texture_audit 100 |
| 3 | `mekanisticrouters` | 23 | APPROVED | **74%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512, dist/mekanisticrouters.hmod (37,178 B, 35 entries, MIT NOTICE bundled, 0 |
| 3 | `wirelesschargers` | 27 | APPROVED | **86%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of wirelesschargers-1.0.9a-neoforge-mc1.21.jar, dist/wirelesschargers.hmo |
| 3 | `entangled` | 28 | APPROVED | **86%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of entangled-1.3.21-neoforge-mc1.21.jar, dist/entangled.hmod (40,152 B, 2 |
| 3 | `itemcollectors` | 31 | APPROVED | **88%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512 of itemcollectors-1.1.10-neoforge-mc1.21.jar, dist/itemcollectors.hmod (4 |
| 3 | `solargeneration` | 38 | APPROVED | **85%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified dist/solargeneration.hmod (144,299 B, 217 entries, AGPLv3 NOTICE bundled), textur |
| 3 | `arseng` | 40 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified dist/arseng.hmod (72,557 B, 118 entries, LGPLv3.0 NOTICE bundled), texture_audit  |
| 3 | `sgearmetalworks` | 41 | APPROVED | **66%** | 100% | 0/0 | 0 (28) | 0 | pass | Verified local staged SHA-512 of sgearmetalworks-1.21.1-1.5.0.jar, dist/sgearmetalworks.hm |
| 3 | `createstockbridge` | 44 | APPROVED | **68%** | 100% | 0/0 | 0 (2) | 0 | pass | Verified SHA-512, dist/createstockbridge.hmod (42,444 B, 33 entries, MIT NOTICE bundled, 0 |
| 3 | `interdimensionalwirelesstransmitter` | 48 | APPROVED | **86%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512, dist/interdimensionalwirelesstransmitter.hmod (111,955 B, 180 entries, M |
| 3 | `appmek` | 49 | APPROVED | **66%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR. Verified dist/appmek.hmod (37,164 B, 46 entries, SHA-256 3d587e5c8e522c25f36c |
| 3 | `xycraft_world` | 50 | APPROVED | **80%** | 100% | 0/0 | 0 (41) | 0 | pass | ARR_USE_JAR. Verified dist/xycraft_world.hmod (664,114 B, SHA-256 60182ef483252d1d3adcae97 |
| 3 | `ae2importexportcard` | 45 | APPROVED | **64%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (MIT). Verified dist/ae2importexportcard.hmod (48,570 B, 0 declared blo |
| 3 | `retrofactorymanager` | 55 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified SHA-512, dist/retrofactorymanager.hmod (40,636 B, 10 entries, MIT NOTICE bundled, |
| 3 | `ae2netanalyser` | 57 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (LGPL-3.0, NOTICE bundled). Verified dist/ae2netanalyser.hmod (1,608,76 |
| 3 | `refinedstorage_mekanism_integration` | 57 | APPROVED | **70%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (MIT, NOTICE bundled). Verified dist/refinedstorage_mekanism_integratio |
| 3 | `merequester` | 75 | APPROVED | **68%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR. Verified dist/merequester.hmod (37,805 B, 24 entries, SHA-256 9c41b7f34884ace |
| 3 | `create_aquatic_ambitions` | 81 | APPROVED | **74%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (MIT, NOTICE bundled). Verified dist/create_aquatic_ambitions.hmod (103 |
| 3 | `oritechthings` | 82 | APPROVED | **68%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR. Verified dist/oritechthings.hmod (106,787 B, 247 entries, SHA-256 b708e11b34e |
| 3 | `mysticalautomation` | 83 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (MIT, LICENSE+NOTICE bundled). Verified dist/mysticalautomation.hmod (9 |
| 3 | `megacells` | 86 | APPROVED | **68%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (LGPLv3.0, LICENSE+NOTICE bundled). Verified dist/megacells.hmod (225,4 |
| 3 | `struts` | 81 | APPROVED | **68%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (MIT, NOTICE bundled). Verified dist/struts.hmod (30,910 B, 13 entries, |
| 3 | `extrastorage` | 107 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (AGPLv3, NOTICE bundled). Verified dist/extrastorage.hmod (204,074 B, 2 |
| 3 | `integratedscripting` | 108 | APPROVED | **66%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (MIT, NOTICE + license-graal.txt bundled). Verified dist/integratedscri |
| 3 | `ae2wtlib` | 85 | APPROVED | **66%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (MIT, NOTICE bundled). Verified dist/ae2wtlib.hmod (62,087 B, 53 entrie |
| 3 | `energymeter` | 130 | APPROVED | **76%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR. Verified dist/energymeter.hmod (40,358 B, 22 entries, SHA-256 9848a6097d76478 |
| 3 | `expandedae` | 120 | APPROVED | **64%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR. Verified dist/expandedae.hmod (84,549 B, 168 entries, SHA-256 7e9f85992e75dab |
| 3 | `mob_grinding_utils` | 174 | APPROVED | **80%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR. Verified dist/mob_grinding_utils.hmod (108,876 B, 223 entries, SHA-256 96168a |
| 3 | `pipez` | 212 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR. Verified dist/pipez.hmod (51,901 B, 61 entries, SHA-256 04490085970d16b95fa4e |
| 3 | `modularbees` | 222 | APPROVED | **58%** | 100% | 0/0 | 0 (20) | 0 | pass | PERMISSIVE_EXTRACT (LGPL-3.0, NOTICE bundled). Verified dist/modularbees.hmod (157,318 B,  |
| 3 | `productivetrees` | 187 | APPROVED | **64%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR. Verified dist/productivetrees.hmod (2,747,959 B, 8,484 entries, SHA-256 4c6cb |
| 3 | `cabletiers` | 262 | APPROVED | **64%** | 100% | 0/0 | 0 (128) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 388 declared blocks). Verified dist/cabletiers.hmod (1 |
| 3 | `integratedterminals` | 305 | APPROVED | **63%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (MIT, NOTICE bundled). Verified dist/integratedterminals.hmod (96,719 B |
| 3 | `create_dragons_plus` | 388 | APPROVED | **68%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (LGPL-3.0-or-later, LICENSE+NOTICE bundled). Verified dist/create_drago |
| 3 | `bits_n_bobs` | 395 | APPROVED | **64%** | 100% | 0/0 | 0 (3) | 0 | pass | PERMISSIVE_EXTRACT (MIT, NOTICE bundled). Verified dist/bits_n_bobs.hmod (1,341,987 B, SHA |
| 3 | `numismatics` | 410 | APPROVED | **76%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled). Verified dist/numismatics.hmod (441,748 B, 428 entrie |
| 3 | `advanced_ae` | 291 | APPROVED | **54%** | 100% | 0/0 | 0 (1) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled). Verified dist/advanced_ae.hmod (3,813,263 B, SHA-256  |
| 3 | `extendedae` | 426 | APPROVED | **58%** | 100% | 0/0 | 0 (6) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled). Verified dist/extendedae.hmod (343,474 B, 676 entries |
| 3 | `xycraft_machines` | 505 | APPROVED | **62%** | 100% | 0/0 | 0 (96) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 37 declared blocks, 67 standalone items / 103 item defs). Verifi |
| 3 | `productivebees` | 524 | APPROVED | **52%** | 100% | 0/0 | 0 (1) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 108 declared blocks, 73 standalone items / 181 item defs). Verif |
| 3 | `logisticsnetworks` | 613 | APPROVED | **62%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, NOTICE bundled, 2 declared blocks, 21 standalone items / 23 item |
| 3 | `xycraft_core` | 517 | APPROVED | **58%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 2 items + 1 fluid, only xycraft_* port declar |
| 3 | `productivemetalworks` | 123 | APPROVED | **72%** | 100% | 0/0 | 0 (44) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 104 declared blocks, 11 standalone items, 44 fluids + 44 buckets |
| 4 | `ars_polymorphia` | 11 | APPROVED | **88%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 0 declared blocks, 0 declared items, 0 data files). Ve |
| 4 | `allthecompressed` | 27 | APPROVED | **94%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 1,794 declared blocks, 1,794 block items). Verified di |
| 4 | `atmcompat` | 30 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 1 declared block, 6 standalone items / 7 item defs). Verified di |
| 4 | `camol` | 31 | APPROVED | **84%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, NOTICE bundled, 1 declared block, 3 items). Verified dist/camol. |
| 4 | `trophymanager` | 39 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 1 declared block trophymanager:trophy). Verified dist/trophymana |
| 4 | `dummmmmmy` | 45 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 1 item dummmmmmy:target_dummy, 1 entity). Ver |
| 4 | `ars_ocultas` | 46 | APPROVED | **80%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 1 declared block ars_ocultas:altar). Verified dist/ars_ocultas.h |
| 4 | `ars_creo` | 47 | APPROVED | **70%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 1 declared block ars_creo:starbuncle_wheel). Verified  |
| 4 | `ars_unification` | 58 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 0 declared blocks, 0 items, 0 data files). Verified di |
| 4 | `alltheores` | 67 | APPROVED | **90%** | 100% | 0/0 | 0 (23) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 121 solid blocks + 23 fluids + 23 molten buckets, 358 creative-t |
| 4 | `potionsmaster` | 75 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 1 declared block potionsmaster:tile_mortar, 49 items / 50 item d |
| 4 | `epitaphs` | 85 | APPROVED | **90%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 1 declared block epitaphs:grave, 1 item, 2 enchantment |
| 4 | `pylons` | 106 | APPROVED | **93%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 5 declared blocks, 5 filter items). Verified dist/pylons.hmod (6 |
| 4 | `allthetweaks` | 110 | APPROVED | **64%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 8 declared blocks, 13 standalone items). Verified dist/allthetwe |
| 4 | `apothic_attributes` | 124 | APPROVED | **74%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 0 declared blocks, 0 items, 22 attributes attached to  |
| 4 | `reliquified_artifacts` | 146 | APPROVED | **52%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 1 item reliquified_artifacts:mimi_dust). Veri |
| 4 | `ars_elemancy` | 67 | APPROVED | **68%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 105 items). Verified dist/ars_elemancy.hmod ( |
| 4 | `livingthings` | 166 | APPROVED | **84%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 1 declared block livingthings:ostrich_nest, 21 entities, 37 item |
| 4 | `allthemodium` | 169 | APPROVED | **72%** | 100% | 0/0 | 0 (9) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 99 declared blocks + 4 fluids + 94 standalone items, 195 creativ |
| 4 | `shiny` | 188 | APPROVED | **85%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, NOTICE bundled, 0 declared blocks, 5 items, 82 eligible mobs). V |
| 4 | `ars_additions` | 199 | APPROVED | **58%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 35 declared blocks, 67 items). Verified dist/ars_addit |
| 4 | `not_enough_glyphs` | 129 | APPROVED | **72%** | 100% | 0/0 | 0 (13) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled, 0 declared blocks, 59 items, 3 mob effects, 2 entities |
| 4 | `starbunclemania` | 142 | APPROVED | **58%** | 100% | 0/0 | 0 (1) | 0 | pass | ARR_USE_JAR (0 ARR leaks, NOTICE bundled, 9 declared blocks, 23 standalone items / 32 item |
| 4 | `ars_technica` | 206 | APPROVED | **58%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, NOTICE bundled, 3 declared blocks: source_motor, precise_relay,  |
| 4 | `waystones` | 380 | APPROVED | **70%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, NOTICE bundled, 44 declared blocks, 55 items / 13 standalone). V |
| 4 | `reliquary` | 456 | APPROVED | **66%** | 94% | 0/0 | 0 (1) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 39 declared blocks, 84 non-block items / 122 item defs). Verifie |
| 4 | `ars_elemental` | 353 | APPROVED | **58%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 31 declared blocks, 127 expected items). Verified dist/ars_eleme |
| 4 | `forbidden_arcanus` | 480 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 146 declared blocks, 113 non-block items / 241 item defs, 139 lo |
| 4 | `apotheosis` | 556 | APPROVED | **64%** | 100% | 0/0 | 0 (12) | 0 | pass | ARR_USE_JAR (0 ARR leaks, NOTICE bundled, 8 declared blocks, 50 items / 42 standalone). Ve |
| 4 | `tempad` | 519 | APPROVED | **74%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 6 declared blocks, 21 items). Rebuilt dist/tempad.hmod (70,595 B |
| 4 | `relics` | 730 | APPROVED | **60%** | 100% | 0/0 | 0 (18) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 25 items). Verified dist/relics.hmod (52,618  |
| 5 | `connectedglass` | 21 | APPROVED | **96%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 119 declared blocks: 68 full, 51 panes, 17 tinted, 112 beacon-ti |
| 5 | `shrink` | 22 | APPROVED | **94%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (LGPL-3.0; NOTICE bundled inside dist/shrink.hmod; 0 declared blocks, 2 |
| 5 | `mcwroofs` | 23 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 605 declared blocks, 607 items, 148 furnace-fuel blocks @ 300t,  |
| 5 | `mcwstairs` | 27 | APPROVED | **97%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 224 declared blocks: 80 wood w/ 300t fuel + 144 stone requires_t |
| 5 | `mcwbridges` | 29 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 145 declared blocks, 146 items incl. pliers, 69 furnace-fuel ite |
| 5 | `treetap` | 29 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 4 declared blocks, 1 item, treetap:tap_extract recipe serializer |
| 5 | `naturescompass` | 33 | APPROVED | **91%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled inside dist/naturescompass.hmod; 0 declared blocks, 1 i |
| 5 | `explorerscompass` | 36 | APPROVED | **91%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (CC BY-NC-SA 4.0; NOTICE bundled inside dist/explorerscompass.hmod; 0 d |
| 5 | `cosmeticarmorreworked` | 39 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 0 declared items, 11 commands). Verified dist |
| 5 | `mcwwindows` | 39 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 310 declared blocks, 315 items [170 fuel], 317 flat MC 26.4.1 re |
| 5 | `mcwlights` | 40 | APPROVED | **94%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 140 declared blocks, 140 items, 140 flat recipes, 14 advancement |
| 5 | `sawmill` | 41 | APPROVED | **82%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 1 Rust-declared block sawmill:sawmill, 53 MC 26.4.1 villager_tra |
| 5 | `crafting_on_a_stick` | 42 | APPROVED | **93%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 9 items, 18 recipes, 1 creative tab, handheld |
| 5 | `trashslot` | 47 | APPROVED | **93%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 0 items, 0 data, 0 bundled assets). Verified  |
| 5 | `sophisticatedstoragecreateintegration` | 52 | APPROVED | **60%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 0 items, 0 data, 0 assets, 11 /ssci commands) |
| 5 | `colorfulhearts` | 53 | APPROVED | **88%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (NOTICE bundled inside dist/colorfulhearts.hmod; 0 declared blocks, 114 |
| 5 | `ftbranks` | 53 | APPROVED | **94%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 0 items, 0 data, 0 assets, 14 /ftbranks subco |
| 5 | `trashcans` | 54 | APPROVED | **84%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 4 declared blocks, 4 items, 4 loot tables, 4 flat recipes, 6 plu |
| 5 | `mcwfurnitures` | 56 | APPROVED | **94%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 652 Rust-declared blocks, 654 items, 654 flat MC 26.4.1 recipes, |
| 5 | `dyenamics` | 58 | APPROVED | **89%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 270 declared blocks, 252 items, 255 recipes, 270 loot tables, 12 |
| 5 | `chipped` | 62 | APPROVED | **90%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 6,981 Rust-declared blocks, 6 tools, 6,981 MC 26.4.1 loot tables |
| 5 | `everythingcopper` | 67 | APPROVED | **88%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 97 Rust-declared blocks, 12 standalone items, 97 loot tables, 73 |
| 5 | `dyenamicsandfriends` | 70 | APPROVED | **85%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 936 Rust-declared blocks, 18 items, 451 self-contained recipes,  |
| 5 | `farmingforblockheads` | 81 | APPROVED | **91%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 8 declared blocks, 11 items, 6 recipes, 6 plural-recipes advance |
| 5 | `ftbessentials` | 92 | APPROVED | **92%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 0 items, 0 assets, 27 commands tested incl. 9 |
| 5 | `ftbultimine` | 96 | APPROVED | **93%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 0 items, 8 clean-room tags, mod_asset_file_co |
| 5 | `polymorph` | 98 | APPROVED | **89%** | 100% | 0/0 | 0 (0) | 0 | pass | PERMISSIVE_EXTRACT (LGPL-3.0-or-later; NOTICE bundled inside dist/polymorph.hmod; 0 declar |
| 5 | `ftbfiltersystem` | 99 | APPROVED | **82%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 1 item smart_filter, 1 recipe, 1 atlas entry) |
| 5 | `craftingtweaks` | 101 | APPROVED | **93%** | 100% | 0/0 | 0 (0) | 0 | pass | ARR_USE_JAR (0 ARR leaks, 0 declared blocks, 0 items, 8 commands, 14 grids). Verified dist |
| 5 | `mcwholidays` | 107 | APPROVED | **95%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42 after #618 fix (stone support floor under unmeltable_snow |
| 5 | `rechiseled` | 120 | APPROVED | **93%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified clean via wave_verify.py (50/50 steps ok, 0 log_errors, 17.97s, sprites=1323), te |
| 5 | `ftbteams` | 131 | APPROVED | **82%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 38/38 headless steps pass (log_errors=[]), covering list |
| 5 | `merrymaking` | 150 | APPROVED | **85%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 50/50 headless steps pass, log_errors=[], 1181 pack file |
| 5 | `almostunified` | 165 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 13/13 headless steps pass (log_errors=[]), covering help |
| 5 | `sophisticateditemactions` | 176 | APPROVED | **72%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 34/34 headless steps pass (log_errors=[]), covering stat |
| 5 | `herbsandharvest` | 207 | APPROVED | **82%** | 100% | 0/0 | 0 (3) | 0 | pass | Verified live on Horizon 0342a42 after #646 stringifying cheese_wheel.json and cheese_caul |
| 5 | `easy_villagers` | 209 | APPROVED | **78%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 38/38 headless steps pass (log_errors=[], 16 pack files, |
| 5 | `cookingforblockheads` | 229 | APPROVED | **76%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 58/58 headless steps pass (log_errors=[], 326 pack files |
| 5 | `ftbchunks` | 238 | APPROVED | **74%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42 after #665 idempotent waypoint spec fix: 33/33 headless s |
| 5 | `structurize` | 268 | APPROVED | **55%** | 100% | 0/0 | 0 (1) | 0 | pass | Verified live on Horizon 0342a42: 66/66 headless steps pass (log_errors=[], 367 pack files |
| 5 | `domum_ornamentum` | 275 | APPROVED | **76%** | 100% | 0/0 | 0 (209) | 0 | pass | Verified live on Horizon 0342a42 after #655 advancement plural `recipes` fix: 85/85 headle |
| 5 | `sophisticatedbackpacks` | 380 | APPROVED | **76%** | 100% | 0/0 | 0 (1) | 0 | pass | Verified live on Horizon 0342a42: 39/39 headless steps pass (log_errors=[], 84 pack files, |
| 5 | `sophisticatedstorage` | 403 | APPROVED | **74%** | 100% | 0/0 | 0 (128) | 0 | pass | Verified live on Horizon 0342a42 after #683 regex narrowing: 67/67 headless steps pass (lo |
| 5 | `ftbquests` | 473 | APPROVED | **54%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 59/59 headless steps pass (log_errors=[], 17 pack files, |
| 5 | `refurbished_furniture` | 575 | APPROVED | **54%** | 100% | 0/0 | 0 (13) | 0 | pass | Verified live on Horizon 0342a42 after #707 doorbell state_light fix: 58/58 headless steps |
| 5 | `journeymap` | 931 | APPROVED | **46%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 32/32 headless steps pass (log_errors=[]), covering jm h |
| 6 | `oritechsablecompat` | 12 | APPROVED | **74%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 23/23 headless steps pass (log_errors=[]), covering all  |
| 6 | `functionalstoragecreateaero` | 17 | APPROVED | **74%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 21/21 headless steps pass (log_errors=[], 1 pack file —  |
| 6 | `waystonessable` | 40 | APPROVED | **66%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 29/29 headless steps pass (log_errors=[]), idempotently  |
| 6 | `createdeliveryrequired` | 124 | APPROVED | **68%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 53/53 headless steps pass (log_errors=[], 11 pack files, |
| 6 | `aeroworks` | 241 | APPROVED | **58%** | 100% | 0/0 | 0 (20) | 0 | pass | Verified live on Horizon 0342a42 after #708 fixes: 62/62 headless steps pass (log_errors=[ |
| 6 | `createpropulsion` | 344 | APPROVED | **66%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42: 91/91 headless steps pass (log_errors=[], 1993 pack file |
| 6 | `mffs` | 245 | APPROVED | **68%** | 100% | 0/0 | 0 (3) | 0 | pass | Verified live on Horizon 0342a42: 45/45 headless steps pass (log_errors=[], 56 pack files, |
| 6 | `simulatedcoasters` | 475 | APPROVED | **36%** | 100% | 0/0 | 0 (8) | 0 | pass | Verified live on Horizon 0342a42: 52/52 headless steps pass (log_errors=[]), covering all  |
| 6 | `stevescarts` | 517 | APPROVED | **42%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified live on Horizon 0342a42 after #726 regex narrowing: 56/56 headless steps pass (lo |
| 6 | `draconicevolution` | 682 | APPROVED | **42%** | 100% | 0/0 | 0 (46) | 0 | pass | Verified live on Horizon 0342a42 after #735 regex narrowing: 133/133 headless steps pass ( |
| 6 | `mahoutsukai` | 823 | APPROVED | **64%** | 100% | 0/0 | 0 (1) | 0 | pass | Verified clean via wave_verify.py (151/151 steps ok, 0 log_errors, 30.31s), texture_audit. |
| 6 | `aeronautics_bundled` | 0 | APPROVED | **48%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified clean via wave_verify.py (51/51 steps ok, 0 log_errors, 9.49s, sprites=1448), tex |
| 6 | `excessive_utilities` | 1175 | APPROVED | **55%** | 100% | 0/0 | 0 (14) | 0 | pass | Verified clean after #776/#785 cube_top follow-up (#790): added clean-room cube_bottom_top |
| 6 | `railcraft` | 1214 | APPROVED | **36%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified clean via wave_verify.py (71/71 steps ok, 0 log_errors, 13.34s, sprites=1326 exac |
| 6 | `supplementaries` | 1242 | APPROVED | **31%** | 100% | 0/0 | 0 (32) | 0 | pass | Verified clean via wave_verify.py (60/60 steps ok, 0 log_errors, 12.6s, sprites=1326 exact |
| 6 | `cataclysm` | 1313 | APPROVED | **48%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified clean via wave_verify.py (52/52 steps ok, 0 log_errors, 11.7s), texture_audit.py  |
| 6 | `aether` | 935 | APPROVED | **58%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified clean after #774 fixes (#778): overrode aether_farmland* (template_cube_bottom_to |
| 6 | `sable` | 826 | APPROVED | **40%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified clean via wave_verify.py (48/48 steps ok, 0 log_errors, 4.65s), texture_audit.py  |
| 6 | `immersiveengineering` | 1841 | APPROVED | **34%** | 100% | 0/0 | 0 (280) | 0 | pass | Verified clean after #767 rejection fix (#775): populated exact state_properties + default |
| 6 | `createthrusters_bundled` | 0 | APPROVED | **48%** | 100% | 0/0 | 0 (0) | 0 | pass | Verified clean via wave_verify.py (104/104 steps ok, 0 log_errors, 11.68s), texture_audit. |

`*` = provisional `STATUS.json` parity (awaiting `@verifier` `APPROVED` sign-off).
