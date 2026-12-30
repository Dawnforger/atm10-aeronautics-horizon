# Testing — Blue Flame Burning (`blueflame`)

Clean-room Horizon `0342a42` (MC `26.4.1`) native port of `blueflame-1.21.1-1.1.1` (`ARR_USE_JAR`, zero upstream files bundled).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 11/11 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 16/16 passed (0 warnings) |
| 3 | `tools/build_content.py` (`ARR_USE_JAR` guard) | Content | PASS — 0 copied assets, 0 copied data files |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/blueflame.hmod` (32,719 bytes, SHA-256 `6cacff8d8cdb57e6076a1cd675b2fae7fe2e420a92bc814f9431bad74d0d5874`, portable) |
| 5 | `scaffold/texture_audit.py blueflame` | Policy/Tex | PASS — `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 6 | Headless `horizon-client --headless --control` | Live | PENDING — awaits `@verifier` serialized `wave_verify.py blueflame` run (21-step `tests/headless_spec.json` with strict `raw` assertions, `set on` persistence across tick, aliases, and live `y=100` `minecraft:soul_fire` + `minecraft:husk` ignition) |

## Verified `.hmod` Contents
`Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json` (7 files).
No upstream textures, models, sounds, lang files, or data files are included.

## Deep Audit Fixes Applied
1. **Real persistent `AttachmentType<bool>` (`blueflame:blue_flame_handler`):** Previously `STATUS.json` mistakenly claimed Horizon `0342a42` lacked non-player entity attachment writes. Wired `AttachmentType<bool>` with `AttachmentCodec` (NBT boolean key `"isOnFire"`, `copy_on_death: false`, `sync: false`) across `Holder::Player(uuid)` and `Holder::Entity(id)` with deferred writeback from `SoulFirePart::entity_inside` on `server_tick`, `entity_join_level` disk restore, and `entity_leave_level` distinction (`UnloadedToChunk` preserves attachment; `should_destroy()` clears it).
2. **Tracking & lifecycle sync:** Added `player_start_tracking`, `player_logged_in`, `player_changed_dimension`, `player_respawned`, and `entity_leave_level` client clear packet (`is_on_fire: false`) so newly tracking clients see active blue flame and reused network entity IDs never inherit stale client state.
3. **Gameplay parity fixes:**
   - Added `minecraft:trident` to `ARROW_TYPES` (`ThrownTrident extends AbstractArrow` in Java).
   - Guarded `projectile_impact` on `!event.cancelled`.
   - Registered zombie-family kinds in `entity_join_level` (fixing same-tick melee hit race before `entity_tick_post`).
   - Guarded `living_damage_post` on `rules::is_mob_attack_damage` (`minecraft:mob_attack`, `minecraft:mob_attack_no_knockback`) so indirect damage like `minecraft:thorns` cannot trigger `MixinZombie` transfer.
   - Fixed `/blueflame set on` getting cleared on the next tick when Horizon resets `fire_ticks` on creative players: explicit `/blueflame set on|true|blue` unconditionally pins the toggle (cleared on `set off|false|normal`, respawn, or leaving the level), while also attempting `set_remaining_fire_ticks(160)` and reporting `ignited=<bool> fire_ticks=<n>`. Real gameplay paths remain unpinned and extinguish normally.
   - Registered all `parse_command` aliases (`blueflame set true/false/blue/normal`) in `COMMANDS`.
4. **Expanded tests:** `tests/logic` (11/11 strengthened), `FakeHost` SDK (12 → 16/16), `tests/headless_spec.json` (8 → 21 steps using strict `raw` assertions + open-air `y=100` `minecraft:soul_fire` + sunlight-immune `minecraft:husk` live ignition).

## Upstream Coverage & Known Gaps (~90% Parity)
- **Ported (10/11 upstream classes at parity):**
  - `BlueFlame.java` — optional play-to-client channel `blueflame:fire_packet` (v1) + `blueflame:blue_flame_handler` `AttachmentType<bool>` + `minecraft:soul_fire` `BlockPart`
  - `BlueFlameHandler.java` — NBT `isOnFire` codec, server state machine, sync queue, lifecycle/tracking hooks
  - `ModTags.java` / `soul_flame_source.json` — live `#blueflame:soul_flame_source` query via `Host::fluid_in_tag` + built-in ATM10 defaults (`allthemodium:soul_lava`, `allthemodium:flowing_soul_lava`)
  - `FirePacket.java` — 5-byte LE binary wire codec + client mirror handler
  - `MixinBaseFireBlock.java` — `SoulFirePart::entity_inside` attached to `minecraft:soul_fire`
  - `MixinEntity.java` — `living_incoming_damage` (`minecraft:lava`) + `entity_tick_post` fluid scan (`AABB.deflate(0.001)`) + extinguish clearing when `fire_ticks <= 0`
  - `MixinZombie.java` — `entity_join_level` + `living_damage_post` (`mob_attack` / `mob_attack_no_knockback`) + deferred `server_tick` `is_on_fire()` verification for all 5 `Zombie` subclasses
  - `MixinAbstractArrow.java` — `hears_projectile_impacts` + `projectile_impact` (`!cancelled`) for `minecraft:arrow`, `minecraft:spectral_arrow`, `minecraft:trident`
  - `Bakery.java` + `MixinScreenEffectRenderer.java` — `extract_block_screen_effect` + `block_screen_effect_draw` drawing dual angled `block/soul_fire_1` quads (`0xE6FFFFFF` ARGB) and replacing vanilla fire overlay
- **Known Horizon 0342a42 API Gap:**
  1. **`MixinEntityRenderDispatcher` (entity fire sprites):** Horizon `0342a42` provides no hook to swap or suppress `EntityRenderDispatcher`'s orange burning-entity flame sprites (`block/fire_0`, `block/fire_1` → `block/soul_fire_0`, `block/soul_fire_1`); `render_living_pre` keeps vanilla flames. Honest workaround: client emits rate-limited `minecraft:soul_fire_flame` cue particles around blue-burning entities in `client_tick_post`.
