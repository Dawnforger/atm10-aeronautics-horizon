# Testing — Blue Flame Burning (`blueflame`)

Clean-room Horizon `0342a42` (MC `26.4.1`) native port of `blueflame-1.21.1-1.1.1` (`ARR_USE_JAR`, zero upstream files bundled).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 11/11 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 12/12 passed (0 warnings) |
| 3 | `tools/build_content.py` (`ARR_USE_JAR` guard) | Content | PASS — 0 copied assets, 0 copied data files |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/blueflame.hmod` (26,565 bytes, SHA-256 `fc475dcb72a464334e840645d693735f7b0a6f8346c7d56885c537ab9336bd14`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | PENDING — awaits orchestrator wave-level `native-build` (`tests/headless_spec.json` checks `/blueflame status`, `set on`, `check`, `set off`) |

## Verified `.hmod` Contents
`Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json`.
No upstream textures, models, sounds, lang files, or data files are included.

## Upstream Coverage & Known Gaps (~82% Parity)
- **Ported:**
  - `BlueFlame.java` — optional play-to-client channel `blueflame:fire_packet` (v1) + `minecraft:soul_fire` `BlockPart` registration
  - `BlueFlameHandler.java` — per-entity blue-burning state machine + sync queue (`rules::BlueFlameState`)
  - `ModTags.java` / `soul_flame_source.json` — live `#blueflame:soul_flame_source` query via `Host::fluid_in_tag` + built-in ATM10 defaults (`allthemodium:soul_lava`, `allthemodium:flowing_soul_lava`)
  - `FirePacket.java` — 5-byte LE binary wire codec + client mirror handler
  - `MixinBaseFireBlock.java` — `SoulFirePart::entity_inside` attached to `minecraft:soul_fire`
  - `MixinEntity.java` — `living_incoming_damage` (`minecraft:lava`) + `entity_tick_post` fluid scan (`AABB.deflate(0.001)`) + extinguish clearing when `fire_ticks <= 0`
  - `MixinZombie.java` — `living_damage_post` + deferred `server_tick` `is_on_fire()` verification for zombie-family attackers (`zombie`, `husk`, `drowned`, `zombified_piglin`, `zombie_villager`)
  - `MixinAbstractArrow.java` — `hears_projectile_impacts` + `projectile_impact` transfer for `minecraft:arrow` / `minecraft:spectral_arrow`
  - `Bakery.java` + `MixinScreenEffectRenderer.java` — `extract_block_screen_effect` + `block_screen_effect_draw` drawing dual angled `block/soul_fire_1` camera-space quads and replacing vanilla fire overlay
  - Diagnostic/test commands: `/blueflame status`, `/blueflame check`, `/blueflame set on`, `/blueflame set off`
- **Known Horizon 0342a42 API Gaps:**
  1. **`MixinEntityRenderDispatcher` (entity fire sprites):** Horizon `0342a42` provides no hook to swap or suppress `EntityRenderDispatcher`'s orange burning-entity flame sprites (`block/fire_0`, `block/fire_1` → `block/soul_fire_0`, `block/soul_fire_1`). As an honest visual cue, the client emits rate-limited `minecraft:soul_fire_flame` particles around blue-burning entities in `client_tick_post`.
  2. **Non-player persistent attachment NBT:** Horizon `0342a42` does not expose generic serializable entity attachment writes for arbitrary non-player entities across chunk reloads/saves; state is kept in memory while entities remain loaded and cleaned up on `entity_leave_level`.
