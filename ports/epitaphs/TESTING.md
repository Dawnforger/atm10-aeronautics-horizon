# Testing — Epitaphs

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (14/14, 0 warnings) |
| 3 | `texture_audit.py epitaphs` | Audit | PASS (`tex=100% ok=True blk=1/1 itm=1/1 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/epitaphs.hmod`, 69,553 bytes, 23 entries incl. `NOTICE`, SHA-256 `6f394915e12f7c44dff3779ce1b968f63856447592525a2ad186aac981ffcd6b`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Resubmitted after fixing `#414` (`epitaphs save @s` shared-literals dispatch; 23/24 prior steps & visual PASS 1/1) |

## Audit Fixes Applied (Wave 4)
- **Bundled `NOTICE` inside `.hmod`** (`mod/NOTICE`, synced by `tools/build_content.py`, enforced & appended if needed in `check.sh`) with LGPL-3.0 attribution for `PERMISSIVE_EXTRACT`.
- **Exact breaking-player check in `break_block`**: replaced 8-block proximity creative check with `host.players().acting_player()` and used the breaking player's actual dimension (`p.dimension(host)`), also removing the grave from owner location history and tracked location on creative break.
- **Prevented XP/item duplication on death**: added `living_experience_drop` and `living_drops` cancellation hooks gated by per-entity suppression maps (cleared on `player_respawned`), ignored cancelled `living_death` events, checked `keep_inventory` before setting `KEY_PLAYER_IS_DEAD`, and cleared XP/inventory properly when `record.is_empty()` with soulbound items or XP.
- **Clickable chat links matching upstream bytecode**: implemented `TextClick::SuggestCommand` + `TextClick::CopyToClipboard` + `TextHover::Text` + colors for grave creation (`/execute in <dim> run tp @s <x> <y> <z>`), highlight hint (`/epitaphs highlight latest`), `/epitaphs uuid` (copy UUID), `/epitaphs list`, and `/epitaphs files` (`/epitaphs recover player|uuid ...`), while preserving exact `.plain()` strings.
- **Access & tracking polish**: fixed `evaluate_grave_access` so an OP claiming their own grave returns `AccessDecision::Owner` instead of `OpBypass`; emitted `msg_grave_op_bypass()` on true OP bypass; cleared `owner_uuid`'s tracked location when an OP claims their grave.
- **Cross-dimension player enumeration**: `all_online_players` now queries `host.players().server_players()` first (falling back to standard dimension scan only when empty).
- **Content/schema audit**: verified `data/epitaphs/enchantment/{soulbound,experience_soulbound}.json`, `data/c/tags/...` (all non-vanilla/non-self refs marked `"required": false`), `data/minecraft/tags/enchantment/non_treasure.json`, `data/epitaphs/horizon/block/grave.json` (`minecraft:bedrock` template matching `variants: {"": ...}`), `assets/epitaphs/models/block/grave.json` (vanilla `minecraft:block/stone` and `minecraft:block/smooth_stone`, no `cube_top`, no `#missing` faces), and `mod/horizon-mod.toml` (`namespaces = []`, zero foreign compat namespaces).
- **`mod/Cargo.toml`**: confirmed `features = ["testing"]` is strictly in `[dev-dependencies]`.
- **Fixed `#414` (`epitaphs save @s` dispatch)**: Horizon puts only literal tokens in `command.literals`, so both `epitaphs save` and `epitaphs save <players:players>` arrive as `["epitaphs", "save"]`. Merged both match arms into `cmd_save` which checks `command.argument("players")` first (handling `Players`, `Player`, `Entities`, `Entity`, and `String`, plus explicit failure reply instead of silent `Some(())`), and verified via `save_targets_distinguish_selector_argument_on_shared_literals`.
