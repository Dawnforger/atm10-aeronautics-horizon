# Effect Grid (`effectgrid`) — Horizon 26.4.1 Dossier

- **Upstream:** `https://github.com/Dawnforger/effect-grid` (MIT License, by Dawnforger)
- **Side:** Client-only (`side = "client"`)
- **Asset policy:** `PERMISSIVE_EXTRACT` (original MIT `icon.png` + `en_us.json`)
- **Features ported:**
  - `GuiLayer` (`effectgrid:effect_grid`) above `minecraft:effects`
  - Suppresses vanilla top-right effect icons via `gui_layer_pre` cancel when enabled & `hideVanillaHud`
  - Duration baseline tracker (`DurationTracker`) for radial sweep progress
  - Clockwise square-edge radial cooldown sweep using `DrawContext::triangles`
  - All 9 anchors, RTL flow, upward rows, 4 grouping modes, 4 sort modes, Roman amplifiers, compact/clock duration format, blinking expiration alpha, category borders
  - 4-tab settings UI (`K`) and live drag-to-position UI with anchor snapping & arrow-key nudging
  - JSON config persistence (`effectgrid.json`) + Horizon Options > Mods toggles + `/effectgrid` commands
