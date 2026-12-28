# Testing — L_Ender's Cataclysm 1.21.1 (`cataclysm`)

Asset policy: `ARR_USE_JAR` — `mod/assets/` is empty and `dist/cataclysm.hmod` contains `0` asset entries and `0` foreign `data/` namespaces. Client assets are layered from the player's local `L_Ender's Cataclysm 1.21.1-3.33.jar` via `[[jar]]` (SHA-512 verified).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 9/9 passed, 0 warnings |
| 2 | Horizon 0342a42 SDK `FakeHost` tests (`mod/`) | Integration | PASS — 4/4 passed, 0 warnings |
| 3 | Content generator (`tools/build_content.py`) | Content | PASS — 138 blocks, 117 items, 12 mob_effects, 12 entity_types, 92 tab items |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `cataclysm.hmod` (117,269 B, SHA-256 `e5d2f151490cc8b9b63cc619efc3787cfc9f39ea363b54185e4d71798eb50418`), `jar cataclysm 3.33 (289f6e8364a6): verified`, portable |
| 5 | Headless `horizon-client --headless --control` | Live | PENDING — awaiting orchestrator wave-level `horizon-launcher native-build` (spec ready in `tests/headless_spec.json`) |

## Key Fixes Applied
- Fixed all Horizon 0342a42 API signatures across `mod/src/game.rs` and `mod/src/lib.rs`:
  - `LevelRandomHost` + `level.hit()` / `victim()` / `causing()` in `living_incoming_damage` and `living_damage_post`
  - `LivingHealEvent` (`&dyn LoopContext`, `event.amount`, `event.cancelled`, `potion_affected`)
  - `should_apply_effect_tick_this_tick` enforcing authentic DoT tick intervals (`abyssal_burn` 20t, `abyssal_curse` 40t, `curse_of_desert` 30t, `ghost_sickness` 40t)
  - `block_step_on` wiring all 6 Cataclysm dungeon trap blocks via cached `BlockState` lookup
  - `server_tick` periodic player armor/relic gear snapshotting (`EquipmentSlot` + `inventory`)
  - `CommandArgumentValue::Id` + `String` support for `<boss:id>` / `<eye:id>`
  - `host.players().server_players()`, `host.commands().feedback(msg)`, `p.give_stack(host, stack)`, `st.shrink(1)`, `item.id(host)`, `block.id(host)`
- Replaced disallowed `minecraft:iron_golem` entity template with `minecraft:ravager` in `tools/build_content.py` for `netherite_monstrosity`, `ender_guardian`, and `ender_golem`.
- Added unit test coverage for `prune_stale`, `check_phase2_post`, `BlessingQueue::len`/`is_empty`, and `CooldownTracker::prune` (0 compiler warnings).
- Expanded `tests/headless_spec.json` with `cataclysm bosses`, `assert_inventory` for `cataclysm:the_incinerator`, and `assert_block` for `cataclysm:altar_of_fire`.
