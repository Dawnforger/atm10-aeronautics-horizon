# Testing — Journeymap

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (16/16 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (9/9 passed, 0 warnings) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`journeymap.hmod`, 40,901 bytes, SHA-256 `86be16a936c253a20cfaaf2e0fcff6c7201a12fb482311ade172cdec607e149b`, portable native-1, `[[jar]]` SHA-512 verified) |
| 4 | Texture audit (`scaffold/texture_audit.py journeymap`) | Audit | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending re-verification (`tests/headless_spec.json` expanded to 31 idempotent steps incl. `pos`, `edit rename/color/group`, `group`, `export`, `temp here`, `clear temp`, `admin show`, 6 scoped forbidden patterns) |

## Deep Audit Fixes Applied
- **Fixed self-deadlock bugs** holding `MutexGuard` across `self.persist_if_dirty()` calls in `wp global delete` (pre-existing) and `wp edit rename|color|move|group`.
- **Fixed hardcoded minimap origin `[0.0, 64.0, 0.0]`** in `minimap_markers` — now reads live `host.camera().map(|c| c.position)`.
- **Fixed chat-detected waypoint suggestion bug** — `suggest_create_command` sanitizes names for Brigadier `<name:word>` and strips `#` from hex colors.
- **Fixed deathpoint naming collision** — `record_death` now picks `max(existing Death_N) + 1` instead of `count + 1`.
- **Fixed `toggle_enabled` dimension preference** — prefers current dimension when duplicate waypoint names exist.
- **Fixed silent invalid-color acceptance** on `wp create` and `wp global add` — now rejects invalid colors with a clear error message.
- **Fixed cross-dimension `wp info` distance** — displays `other dimension` instead of misleading Euclidean meters, and surfaces `origin` when non-default.
- **Added server admin permissions (`ServerOption`, `TeleportOption`, `ServerPermissions`, `JMP1` persistence)** with `/jm admin show|set|reset` (op 2), authoritative op-level enforcement on `global add|delete`, `pos`/`pos share` (`hide_coordinates`), `wp here|add|create|temp` (`allow_waypoints`, `global_waypoints_only`), `wp share` (`allow_share`), `player_died` (`allow_death_points`), and `wp tp` (`teleport`, `cross_dim_teleport`).
- **Added missing commands & lifecycle hooks**: `/jm pos share`, `/jm wp temp here|add`, `/jm wp edit rename|color|move|group`, `/jm wp group <group> [dim]`, `/jm wp export [dim]`, `client_player_logging_in` UUID capture, and `player_logged_out` dirty-flush persistence.
- **Added missing settings & hotkeys**: `waypoint.min_distance`, `waypoint.max_distance`, `toggle_waypoints`, `toggle_rotate`, `cycle_corner`.
- **Note on `FakeHost` test shim**: `mod/src/game.rs` uses `#[cfg(test)]` fallback to `host.commands().feedback("ERROR: ...")` inside `game::fail` solely because SDK `FakeHost` does not stub `ServerHost::mod_command_fail`; production `.hmod` calls `host.mod_command_fail` unchanged.

## Asset Policy Audit (`ARR_USE_JAR`)
- `tools/build_content.py` refuses to pack any files under `mod/assets/` or `mod/data/`.
- Packaged `.hmod` verified via `zipfile` (7 entries): `horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `uses.json`, and clean-room `src/{rules,game,lib}.rs`. Zero upstream textures, models, shaders, sounds, or lang files bundled.
- `namespaces = []` in `horizon-mod.toml` (zero foreign compat namespaces); `[[jar]]` layers `assets/journeymap` via exact SHA-512 `8900ee4cdb7d1ffb6559decdeec84ad479d04b2e7b01a60be9f6e328809af2bfd7a80077b7da0e49bc96261fe8fe274ba33c62f6c9f65302c783ed823c4ff746`.
- `features = ["testing"]` is in `[dev-dependencies]` only.
