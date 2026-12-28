# Dossier: Crafting Tweaks (`craftingtweaks`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/craftingtweaks-neoforge-1.21.1-21.1.11.jar`
- **SHA-512:** `e1869211c2e037bdaadbe9b9f592d4ccfb7ab94d7ba6803629d6525945edc05db973db6bd7568f2af4550ae4616ae6cbb832e1684412ba439d37f523b564d9a7`
- **Size:** 256,086 bytes
- **Loader:** neoforge | **Version:** 21.1.11
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** BlayTheNinth
- **URL:** https://mods.twelveiterations.com/minecraft/craftingtweaks
- **Dependencies:** balm
- **Totals:** 101 classes, 0 blockstates, 0 item models, 40 en_us lang keys

## Description

Allows you to rotate, balance or clear the crafting matrix by the press of a button, in any (supported) crafting window.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/craftingtweaks/`**: `lang`: 10, `gui.png`: 1

## Top Java Packages

- `net.blay09.mods.craftingtweaks.api` (27 classes)
- `net.blay09.mods.craftingtweaks.api.impl` (17 classes)
- `net.blay09.mods.craftingtweaks.crafting` (12 classes)
- `net.blay09.mods.craftingtweaks.network` (12 classes)
- `net.blay09.mods.craftingtweaks.client` (10 classes)
- `net.blay09.mods.craftingtweaks` (8 classes)
- `net.blay09.mods.craftingtweaks.registry` (8 classes)
- `net.blay09.mods.craftingtweaks.config` (5 classes)
- `net.blay09.mods.craftingtweaks.command` (1 classes)
- `net.blay09.mods.craftingtweaks.compat` (1 classes)

## Key Java Classes (Sample)

### events
- `net/blay09/mods/craftingtweaks/IMCHandler`
- `net/blay09/mods/craftingtweaks/api/CraftingTweaksDefaultHandlers`
- `net/blay09/mods/craftingtweaks/api/GridBalanceHandler`
- `net/blay09/mods/craftingtweaks/api/GridClearHandler`
- `net/blay09/mods/craftingtweaks/api/GridGuiHandler`
- `net/blay09/mods/craftingtweaks/api/GridRefillHandler`
- `net/blay09/mods/craftingtweaks/api/GridRotateHandler`
- `net/blay09/mods/craftingtweaks/api/GridTransferHandler`
- `net/blay09/mods/craftingtweaks/api/NoopHandler`
- `net/blay09/mods/craftingtweaks/api/impl/DefaultFourByFourGridRotateHandler`
- `net/blay09/mods/craftingtweaks/api/impl/DefaultGridBalanceHandler`
- `net/blay09/mods/craftingtweaks/api/impl/DefaultGridClearHandler`
- `net/blay09/mods/craftingtweaks/api/impl/DefaultGridGuiHandler`
- `net/blay09/mods/craftingtweaks/api/impl/DefaultGridRefillHandler`
- `net/blay09/mods/craftingtweaks/api/impl/DefaultGridRotateHandler`
- `net/blay09/mods/craftingtweaks/api/impl/DefaultGridTransferHandler`
- `net/blay09/mods/craftingtweaks/api/impl/DefaultRectangleGridRotateHandler`

### commands
- `net/blay09/mods/craftingtweaks/command/CraftingTweaksCommand`

### config
- `net/blay09/mods/craftingtweaks/config/CraftingTweaksConfig`
- `net/blay09/mods/craftingtweaks/config/CraftingTweaksConfigData`
- `net/blay09/mods/craftingtweaks/config/CraftingTweaksMode`
- `net/blay09/mods/craftingtweaks/network/SyncCraftingTweaksConfigMessage`
- `net/blay09/mods/craftingtweaks/registry/ConfigJsonCompatLoader`

### network
- `net/blay09/mods/craftingtweaks/network/BalanceMessage`
- `net/blay09/mods/craftingtweaks/network/ClearMessage`
- `net/blay09/mods/craftingtweaks/network/CompressMessage`
- `net/blay09/mods/craftingtweaks/network/CraftStackMessage`
- `net/blay09/mods/craftingtweaks/network/HelloMessage`
- `net/blay09/mods/craftingtweaks/network/ModNetworking`
- `net/blay09/mods/craftingtweaks/network/RefillLastCraftedMessage`
- `net/blay09/mods/craftingtweaks/network/RotateMessage`
- `net/blay09/mods/craftingtweaks/network/SyncCraftingTweaksConfigMessage`
- `net/blay09/mods/craftingtweaks/network/TransferStackMessage`

