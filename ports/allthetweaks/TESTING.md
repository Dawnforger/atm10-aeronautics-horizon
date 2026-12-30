# Testing: AllTheTweaks (`allthetweaks`)

- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1, commit `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang bundled; external client-only `[[jar]]` verified by SHA-512 against `https://mediafilez.forgecdn.net/files/9047/119/allthetweaks-1.21.1-2.12.1.jar`)
- **Namespaces:** `allthetweaks` (implicit via `id = "allthetweaks"`; `namespaces = []` so foreign mod namespaces `mekanism`, `silentgear`, and `villagesandpillages` never collide)

## Automated Checks (`bash ports/allthetweaks/check.sh`)

1. **Pure-Rust logic tests (`tests/logic/`):** `9 passed; 0 failed` (0 warnings)
   - `mod_id_and_all_catalog_ids_are_valid` (verifies all block/item/sound IDs are real block IDs, not sound-group names)
   - `block_catalog_matches_tweak_blocks_exact_properties` (all 8 blocks match `TweakBlocks.class` hardness, resistance, sound, occlusion, facing)
   - `item_catalog_matches_shiny_and_wither_compass` (all 13 items, 4 shiny glint items, `withers_compass`)
   - `all_nine_packmodes_match_upstream_cfg_classes` (all 9 `cfg*` profiles 0..=8 + out-of-range fallback)
   - `resolve_pack_profile_respects_blank_fallbacks_and_overrides`
   - `horizontal_facing_and_opposite_yaw_match_minecraft` (wrap-around & boundary angles)
   - `wither_compass_rule_exact_match` (`minecraft:wither`, 200 ticks, amp 0)
   - `compat_mixin_rules_match_upstream` (`PipezUpgradeMixin`, `TreeFeatureMixin`, `IdDispatchCodecMixin`, `MixinMeteoriteStructure`, `MixinBaseMachineBlock`, `NameBrandsOnly`/`TitleWin`)
   - `command_parser_and_formatter` (`/allthetweaks info|items|blocks|packmode <n>`)

2. **FakeHost SDK tests (`mod/`):** `5 passed; 0 failed` (0 warnings)
   - `registers_cleanly_on_fake_host` (via `testing::with_mods`)
   - `register_commands_exposes_all_subcommands` (4 usages)
   - `run_mod_command_info_items_blocks_packmode_and_ignores_other` (`Flow::Cancel` vs `Flow::Continue`)
   - `wither_compass_rule_gates_selected_slot_on_fake_host` (`FakeHost::join`, `PlayersHost::player`, `main_hand`)
   - `mini_portal_facing_matches_vanilla_opposite_direction`

3. **Content build (`tools/build_content.py`):**
   - 8 block declarations (`data/allthetweaks/horizon/block/*.json`)
   - 13 standalone item declarations (`data/allthetweaks/horizon/item/*.json`, 4 with `minecraft:enchantment_glint_override: true`)
   - 1 creative tab (`data/allthetweaks/horizon/creative_tab/creative_tab.json`, all 21 items)
   - 8 recipes (4 shaped 3x3 + 4 shapeless 1->9, Horizon 26.4.1 string ingredient syntax)
   - 8 block loot tables (self-drop with `minecraft:survives_explosion`)
   - 8 recipe unlock advancements
   - 11 tags (2 `allthetweaks` item tags + 9 `c:` storage block tags)
   - 21 minimal 26.4.1 item definitions (`assets/allthetweaks/items/*.json`)
   - Client-only `[[jar]]` staged idempotently (5 asset prefixes, no `data/` prefixes so headless/server runs never need the jar)

4. **Pack & check (`.hmod`):**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/allthetweaks.hmod`
   - `Nightly compatibility: portable.`
   - `jar allthetweaks 2.12.1 (0281a730712c): verified`
   - Bundle audit confirmed **zero** upstream textures, models, sounds, or lang files inside `.hmod`.

## Wave 4 audit update

- `texture_audit.py allthetweaks`: `tex=100% ok=True blk=8/8 itm=21/21 mtex=0 arr=0` (earlier 64% was an audit false positive: unqualified jar texture ids like `block/end_stone` resolve to `minecraft:`; fixed in scaffold by coordinator). Upstream `mini_*` diorama models are kept via `[[jar]]`.
- Loot tables migrated to the 26.4.1 schema (`rolls: 1`, pool-level `condition: {type}`, no `bonus_rolls`).
- `nether_star_block` recipe uses `minecraft:nether_star` (Horizon ships no `c:nether_stars`).
- `assets/minecraft/atlases/blocks.json` registers `allthetweaks:block/{atm_star_block,ender_pearl_block,greg_star_block,nether_star_block,trophy_atm}`.
- Cross-mod data (mekanism crusher recipe, silentgear tier5 tag) is inlined in `mod/src/optional_data.rs` and emitted by `data_pack_files` only when the mod is loaded (FakeHost test `data_pack_files_gated_on_mekanism_and_silentgear`).
- Logic tests now 15/15 (adds 6 data-schema checks incl. ARR guard: only `.json` clean-room files in `mod/assets`); FakeHost 7/7.

## Live Headless Spec (`tests/headless_spec.json`)

Pending wave-level run (not run inside worker per swarm rules; live runs currently paused by launcher run-lease). 85 steps, open-air `y=100`:
- `allthetweaks info|items|blocks|packmode <n>` message assertions
- all 8 blocks: `setblock`, `assert_block`, `loot give @p mine` -> `assert_inventory` self-drop
- 4 `mini_nether[facing=*]` states
- all 13 items via `give` + `assert_inventory`
- forbidden log patterns: missing texture/model for `allthetweaks:`, `recipes: invalid ingredient`, `invalid data file`, unregistered serializers, panics
