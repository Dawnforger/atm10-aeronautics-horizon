# Testing — Epitaphs

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8/8, 0 warnings) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/epitaphs.hmod`, 63,543 bytes, SHA-256 `90e2a317f4aec7c4bdc2a11bb05fdfda4332cf9a17c578409126ccae325b9fbd`, portable) |
| 4 | Headless `horizon-client --headless --control` smoke | Live | Pending wave-level `native-build` (`tests/headless_spec.json` ready) |

## Verification Notes
- `tools/build_content.py` extracted & converted `data={'copied': 6, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}` and `assets=6`.
- Omitted foreign compat tag namespaces (`cataclysm`, `ftbchunks`) so no namespace collisions occur.
- `mod/horizon-mod.toml` leaves `namespaces = []` because `id = "epitaphs"` implicitly owns `epitaphs` (`cargo-horizon-mod build` rejects duplicate listing).
- `mod/Cargo.toml` keeps `features = ["testing"]` strictly in `[dev-dependencies]`.
- Fixed XP duplication on death by clearing player XP points and levels alongside `take_inventory(host)` in `handle_player_death` (`saved_xp` restores on respawn; `remaining_xp` restores on grave claim).
