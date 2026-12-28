# Dossier: Simple Weather (`simple_weather`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/simple_weather-1.0.13-hotfix.jar`
- **SHA-512:** `9c7d4480e442398dbf3642b819533491d987f9e1a1baf1427c9b04e224c4cc30eae82632881e5d4b3a56b13f98d2b3b9e5007c88c0c995a11c3f27f38099f5a2`
- **Size:** 82,792 bytes
- **Loader:** neoforge | **Version:** 1.0.13-hotfix
- **License:** All rights reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** Soaryn
- **URL:** https://github.com/Soaryn/XyCraftTracker/issues
- **Dependencies:** none
- **Totals:** 13 classes, 0 blockstates, 0 item models, 19 en_us lang keys

## Description

An alternative, yet elegant solution to Minecraft's weather effects

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/simple_weather/`**: `particles`: 2, `lang`: 1, `textures`: 1

## Top Java Packages

- `tv.soaryn.simpleweather` (8 classes)
- `tv.soaryn.simpleweather.particles` (4 classes)
- `tv.soaryn.simpleweather.mixins` (1 classes)

## Key Java Classes (Sample)

### events
- `tv/soaryn/simpleweather/mixins/WeatherLevelRendererMixin`

### config
- `tv/soaryn/simpleweather/SimpleWeatherConfig`

