# Testing — Not Enough Glyphs

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **9/9 passed** (`catalog_matches_upstream_counts`, `random_filter_probability_matches_upstream_formula`, `all_filters_evaluate_accurately`, `ray_and_chaining_formulas`, `resize_stuffed_and_flatten_math`, `contingency_lifecycle_and_expire_bounds`, `spell_binder_slots_dyes_and_thread_modifiers`, `damage_source_classifiers`, `mod_id_and_id_helpers`) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **2/2 passed** (`commands_and_binder_workflow_on_fake_host`, `contingencies_and_stuffed_crush_hooks_fire_cleanly`) |
| 3 | Content build (`tools/build_content.py`) | Assets/Data | **Passed** — 59 items (45 glyphs, 13 focus threads, `spell_binder`), 3 mob effects (`grow`, `shrink`, `stuffed`), 2 thrown entity types (`trailing_projectile`, `missile_projectile`), 1 creative tab, 21 vanilla-compatible crafting recipes (using `minecraft:iron_chain` for 26.4.1), 68 textures, 118 lang keys; zero foreign namespaces emitted |
| 4 | `cargo-horizon-mod build` + `check` | Package | **Passed** — `dist/not_enough_glyphs.hmod` (`Nightly compatibility: portable`, unsigned) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | **pending** — orchestrator runs wave-level `horizon-launcher native-build`; real mod-specific checks are ready in `tests/headless_spec.json` |
