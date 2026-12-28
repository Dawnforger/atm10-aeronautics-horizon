# Testing Report: Apothic Attributes (`apothic_attributes`)

- **Mode:** `native`
- **Asset policy:** `PERMISSIVE_EXTRACT` (MIT License, `Shadows_of_Fire`)
- **Source jar:** `ApothicAttributes-1.21.1-2.11.0.jar`
- **Horizon target:** `nightly-2026-12-25-0342a42` (MC `26.4.1`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/apothic_attributes.hmod` (134,037 bytes, SHA-256 `c35b6f4967519e9226501061a8dbded4897134e865ec04c59afde977c38db14d`, portable)

## Automated Checks (`bash ports/apothic_attributes/check.sh`)

| Step | Result | Details |
| --- | --- | --- |
| 1/4 Logic unit tests (`tests/logic`) | **PASS** (11/11) | 0 warnings; tests all 22 attribute defs, `ALConfig` defaults, `ALCombatRules` armor/toughness/shred/pierce/negative-armor/prot formulas, multi-crit loop, vanilla crit floor, dodge seed & roll, life steal, overheal cap, aux fire/cold/current-hp formulas, bleeding/detonation/sundering/knowledge effects, draw speed delta, XP/break/heal/proj scaling, damage-type tags, command arg parser, value formatting. |
| 2/4 FakeHost SDK tests (`mod`) | **PASS** (4/4) | 0 warnings; tests `with_mods` + `FakeHost` registration, command usage definitions, crit roll & modifier id monotonicity, XP cache defaults. |
| 3/4 Content generation (`tools/build_content.py`) | **PASS** | Extracted 26 assets (excl. `patchouli_books/`), patched `en_us.json` with `attribute.name.apothic_attributes.*` keys, emitted 7 `horizon/mob_effect/*.json`, 31 `horizon/potion/*.json`, 99 `minecraft:brewing` recipes (37 mixes + 31 splash + 31 lingering), 5 `damage_type/*.json`, 2 normalized `tags/damage_type/*.json`. Only namespace emitted: `apothic_attributes`. |
| 4/4 `cargo-horizon-mod build` + `check` | **PASS** | Native library built against SDK `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, check passed, **Nightly compatibility: portable**. |

## Headless Live Verification

- Spec prepared at [`tests/headless_spec.json`](file:///home/dawn/Documents/Claude/atm10a-horizon-ports/ports/apothic_attributes/tests/headless_spec.json):
  - Runs `/apoth_attrs` and asserts `"Apothic Attributes (22 registered)"`
  - Runs `/apoth_attr_info crit_chance` and asserts `"apothic_attributes:crit_chance"`
  - Gives `apothic_attributes:sundering` effect via `/effect give`
  - Gives `apothic_attributes:flying` potion via `/give`
  - Forbids `failed to load mod.*apothic_attributes` and `panicked at.*apothic_attributes`
- Status: **`pending_wave_native_build`** (orchestrator executes wave-level `horizon-launcher native-build` after swarm workers complete).

## Implemented Hooks & Features

- **22 registered attributes** via `Registrar::declare_attribute` (with exact upstream defaults, min/max bounds, `syncable = true`, `Sentiment`, and `AttributeDisplay::Ranged`/`Percentage`/`Boolean`).
- **7 custom mob effects** (`bleeding`, `detonation`, `grievous`, `knowledge`, `sundering`, `vitality`, `flying`) + **31 custom potions** + **99 brewing recipes** + **5 damage types**.
- **Hooks:** `register`, `register_commands`, `run_mod_command`, `server_tick`, `living_incoming_damage` (dodge, sundering, projectile_damage, current_hp_damage, multi-crit, pre-damage HP tracking), `living_damage_post` (queues life_steal & overheal), `critical_hit` (vanilla crit_damage floor), `living_heal` (healing_received scaling & cancel at <= 0), `living_experience_drop`, `block_drops` (cached XP multiplier), `player_break_speed` (mining_speed scaling), `living_entity_use_item_tick` (draw_speed for bow/crossbow/trident), `apply_effect_tick` (bleeding & detonation).
- **Commands:** `/apoth_attrs`, `/apoth_attr_info <attribute:word>`, `/add_bonus_modifier <attribute:id> <op:word> <value:number> [slot:word]` (op level 2).

## Honest API / Parity Gaps

See `gaps` in [`STATUS.json`](file:///home/dawn/Documents/Claude/atm10a-horizon-ports/ports/apothic_attributes/STATUS.json) for the full list of Horizon 0342a42 API limitations and unported client UI features.
