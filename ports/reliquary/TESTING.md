# Testing: Reliquary Reincarnations (`reliquary`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/reliquary.hmod` (90 KB, portable)

## Automated Checks Performed

1. **Pure-Rust domain logic (`tests/logic`, 11/11 passed):**
   - `mod_id_and_normalization`
   - `damage_and_entity_classifiers`
   - `alkahestry_tome_charge_craft_drain` (exact charging/crafting/drain values + 1000 cap)
   - `infernal_tear_exact_values` (exact 32-entry XP table from Reliquary 2.0.81)
   - `alkahestry_altar_activation_and_countdown` (3 redstone cost, 24,000 base ticks + variance)
   - `lilypad_growth_potency_ranges`
   - `interdiction_torch_and_fortune_coin_vectors`
   - `handgun_magazines_firing_and_skill_scaling` (8 rounds, skill 0..20 cooldown/reload scaling, Exorcism 2.5x vs undead)
   - `melee_relics_and_protection_math` (Mercy Cross 2x undead, Magicbane +2/enchant, Angelheart 25% heal, Angelic Feather 50% hunger cost, Twilight Cloak max light 4)
   - `mob_charms_and_drop_rolls` (all 14 Mob Charm definitions + deterministic Looting drop rolls)
   - `player_relic_state_transitions` (Ender Staff modes/pearls/Wraith Node, Hero Medallion XP, Rending Gale feathers/modes, Void Tear storage)

2. **FakeHost SDK & Hook tests (`mod`, 6/6 passed):**
   - `registers_cleanly_on_fake_host`
   - `command_placeholders_follow_horizon_rules` (verifies no `:int>` / `:word>` placeholders)
   - `reliquary_commands_execute_state_transitions` (`/reliquary info`, `tome charge`, `tome craft`, `tear value`, `handgun load`)
   - `passive_cache_protects_against_wither_fire_drown_fall` (Witherless Rose, Infernal Claws, Kraken Shell, Angelic Feather, Angelheart Vial)
   - `hero_medallion_absorbs_xp_pickup`
   - `altar_state_machine_completes_on_server_tick`

3. **Content generation (`tools/build_content.py`):**
   - Emits 39 clean-room `data/reliquary/horizon/block/*.json` declarations (all `"sounds"` verified as real vanilla block IDs).
   - Emits 84 clean-room `data/reliquary/horizon/item/*.json` declarations.
   - Emits 122 clean-room `assets/reliquary/items/*.json` 26.4.1 item model definition pointers.
   - Wires client-only `[[jar]]` layer (`take = ["assets/reliquary", "assets/minecraft/atlases"]`) via `use-jar` (idempotent; verified 0 ARR textures/models/sounds/lang files inside `.hmod` and 0 foreign namespaces).

4. **Horizon build & API audit:**
   - `cargo-horizon-mod horizon-mod build`: **PASS** (`libreliquary.so`, `Nightly compatibility: portable.`)
   - `cargo-horizon-mod horizon-mod check --uses`: **PASS** (401 API items: 3 Part kinds, 2 capabilities, 98 fields/variants, 15 hooks, 41 hook arguments)
   - `cargo-horizon-mod horizon-mod check reliquary.hmod`: exits 1 with `jar reliquary 2.0.81 (da8683e2ce9f): not found by SHA-512` (expected for unpinned CurseForge-only jars not indexed on Modrinth; staged locally in `~/.local/share/horizon/jars/`).

5. **Headless live test spec:**
   - Updated `tests/headless_spec.json` with live assertions for `/reliquary info`, `/reliquary tome charge 100`, `/reliquary tear value minecraft:nether_star`, `/reliquary handgun load reliquary:exorcism_magazine`, `give @s reliquary:handgun 1`, and `setblock 0 70 0 reliquary:alkahestry_altar`.
   - Status: `pending_wave_native_build` (per orchestrator instructions, `horizon-launcher native-build` is run at wave level).
