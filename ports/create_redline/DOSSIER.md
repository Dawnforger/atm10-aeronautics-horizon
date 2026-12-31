# Create: Redline (`create_redline`) — Horizon 26.4.1 Dossier

- **Upstream:** `https://github.com/Dawnforger/create-redline` (MIT License, by Dawnforger)
- **Side:** Both (`side = "both"`)
- **Asset policy:** Clean-room procedural textures (zero Create ARR assets); 3×3 Steam Redliner housing + dual-stage rotor geometry adapted from Dawnforger's MIT `gen_turbine_models.py`.
- **Blocks (14):**
  - `{allthemodium,vibranium,unobtainium}_{shaft,cogwheel,large_cogwheel,gearbox}` (12 transmission parts with `axis` + `glow` 0..6 light levels)
  - `steam_redliner` (`facing`, `rotor`, `running`) + `steam_redliner_structure` (8-block invisible 3×3 housing)
- **Items (3):** `{allthemodium,vibranium,unobtainium}_sheet` (tagged `c:plates/*`)
- **Interop:** Exposes `mod_api::KINETIC` (`horizon:kinetic`) capability and validates `create:fluid_tank` + `create:blaze_burner[blaze=seething]` boilers directly.
