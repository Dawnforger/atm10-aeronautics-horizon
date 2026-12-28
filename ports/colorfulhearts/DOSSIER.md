# Dossier: Colorful Hearts (`colorfulhearts`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/colorfulhearts-neoforge-1.21.1-10.5.9.jar`
- **SHA-512:** `4791dddc6932a74c28a5e58b51865c09a6be0715bf235eb4d95a050a9130b4013cf4883d35f7c7ccea6997534a0e3cd0e5ec59b79acc8ce01f52d230d476a889`
- **Size:** 156,588 bytes
- **Loader:** neoforge | **Version:** 10.5.9
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Terrails
- **URL:** https://github.com/Terrails/colorful-hearts
- **Dependencies:** none
- **Totals:** 53 classes, 0 blockstates, 0 item models, 14 en_us lang keys

## Description

A client side mod that replaces multiple vanilla heart rows with a single row using colored hearts

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Asset Inventory (`assets/`)

- **`assets/colorfulhearts/`**: `textures`: 110, `lang`: 4
- **`assets/minecraft/`**: `atlases`: 1

## Top Java Packages

- `terrails.colorfulhearts.api.heart.drawing` (7 classes)
- `terrails.colorfulhearts.api.neoforge.event` (6 classes)
- `terrails.colorfulhearts.config` (6 classes)
- `terrails.colorfulhearts.api.event` (5 classes)
- `terrails.colorfulhearts.config.screen` (4 classes)
- `terrails.colorfulhearts.render` (4 classes)
- `terrails.colorfulhearts.neoforge` (3 classes)
- `terrails.colorfulhearts.neoforge.compat` (3 classes)
- `terrails.colorfulhearts` (2 classes)
- `terrails.colorfulhearts.compat` (2 classes)
- `terrails.colorfulhearts.config.screen.base` (2 classes)
- `terrails.colorfulhearts.config.screen.widgets` (2 classes)
- `terrails.colorfulhearts.render.atlas.sources` (2 classes)
- `terrails.colorfulhearts.api.heart` (1 classes)
- `terrails.colorfulhearts.mixin` (1 classes)
- `terrails.colorfulhearts.neoforge.mixin.compat.appleskin` (1 classes)
- `terrails.colorfulhearts.neoforge.mixin.compat.farmersdelight` (1 classes)
- `terrails.colorfulhearts.neoforge.render` (1 classes)

## Key Java Classes (Sample)

### events
- `terrails/colorfulhearts/api/event/HeartRegistry`
- `terrails/colorfulhearts/api/event/HeartRenderEvent`
- `terrails/colorfulhearts/api/event/HeartSingleRenderEvent`
- `terrails/colorfulhearts/api/neoforge/event/NeoHeartRegistryEvent`
- `terrails/colorfulhearts/api/neoforge/event/NeoHeartRenderEvent`
- `terrails/colorfulhearts/api/neoforge/event/NeoHeartSingleRenderEvent`
- `terrails/colorfulhearts/api/neoforge/event/NeoHeartUpdateEvent`
- `terrails/colorfulhearts/mixin/PlayerTabOverlayMixin`
- `terrails/colorfulhearts/neoforge/NeoMixinPlugin`
- `terrails/colorfulhearts/neoforge/mixin/compat/appleskin/HUDOverlayHandlerAccessor`
- `terrails/colorfulhearts/neoforge/mixin/compat/farmersdelight/HUDOverlaysMixin`
- `terrails/colorfulhearts/neoforge/render/RenderEventHandler`

### config
- `terrails/colorfulhearts/config/ConfigOption`
- `terrails/colorfulhearts/config/ConfigUtils`
- `terrails/colorfulhearts/config/Configuration`
- `terrails/colorfulhearts/config/SimpleConfigOption`
- `terrails/colorfulhearts/config/screen/ColorSelectionScreen`
- `terrails/colorfulhearts/config/screen/ConfigurationScreen`
- `terrails/colorfulhearts/config/screen/HeartType`
- `terrails/colorfulhearts/config/screen/base/ScrollableWidgetList`
- `terrails/colorfulhearts/config/screen/widgets/HeartColorEditBox`
- `terrails/colorfulhearts/config/screen/widgets/LabelLine`

### menus_screens
- `terrails/colorfulhearts/config/screen/ColorSelectionScreen`
- `terrails/colorfulhearts/config/screen/ConfigurationScreen`
- `terrails/colorfulhearts/config/screen/HeartType`
- `terrails/colorfulhearts/config/screen/base/ScrollableWidgetList`
- `terrails/colorfulhearts/config/screen/widgets/HeartColorEditBox`
- `terrails/colorfulhearts/config/screen/widgets/LabelLine`

