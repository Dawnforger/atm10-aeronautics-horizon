# Dossier: CosmeticArmorReworked (`cosmeticarmorreworked`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/cosmeticarmorreworked-1.21.1-v1-neoforge.jar`
- **SHA-512:** `0bfae4647f98b172edc8029b782b4d812eb9a439decfb9f30460890e565f5c684b64e2377e1b8a1b820e9dc69f65e6cd48fee5d1d9fcebb8cd3278e9a4b8b318`
- **Size:** 92,722 bytes
- **Loader:** neoforge | **Version:** 1.21.1-v1-neoforge
- **License:** Minecraft Mod Public License 1.0.1 → **Policy:** `ARR_USE_JAR`
- **Authors:** zlainsama
- **URL:** -
- **Dependencies:** none
- **Totals:** 39 classes, 0 blockstates, 0 item models, 5 en_us lang keys

## Description

This mod allows you to wear two sets of armor, one for display, one for function. You can also hide armor for your skin. For PVP, you can stop the mod from functioning on your client side.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/cosmeticarmorreworked/`**: `lang`: 11, `textures`: 1

## Top Java Packages

- `lain.mods.cos.impl` (7 classes)
- `lain.mods.cos.impl.inventory` (7 classes)
- `lain.mods.cos.impl.client.gui` (7 classes)
- `lain.mods.cos.impl.client` (6 classes)
- `lain.mods.cos.impl.network.payload` (6 classes)
- `lain.mods.cos.api.inventory` (1 classes)
- `lain.mods.cos.api.event` (1 classes)
- `lain.mods.cos.api` (1 classes)
- `lain.mods.cos.impl.network` (1 classes)
- `lain.mods.cos.init` (1 classes)
- `lain.mods.cos.init.neoforge` (1 classes)

## Key Java Classes (Sample)

### events
- `lain/mods/cos/api/event/CosArmorDeathDrops`
- `lain/mods/cos/impl/client/PlayerRenderHandler`
- `lain/mods/cos/impl/client/KeyHandler`
- `lain/mods/cos/impl/client/GuiHandler`

### config
- `lain/mods/cos/impl/ModConfigs`

### menus_screens
- `lain/mods/cos/impl/client/gui/IShiftingWidget`
- `lain/mods/cos/impl/client/gui/GuiCosArmorInventory`
- `lain/mods/cos/impl/client/gui/GuiCosArmorToggleButton`
- `lain/mods/cos/impl/client/gui/ICreativeInvWidget`
- `lain/mods/cos/impl/client/gui/GuiCosArmorButton`
- `lain/mods/cos/impl/client/gui/InventoryScreenAccess`

### network
- `lain/mods/cos/impl/network/payload/PayloadSetHiddenFlags`
- `lain/mods/cos/impl/network/payload/PayloadOpenCosArmorInventory`
- `lain/mods/cos/impl/network/payload/PayloadSyncCosArmor`
- `lain/mods/cos/impl/network/payload/PayloadSyncHiddenFlags`
- `lain/mods/cos/impl/network/payload/PayloadOpenNormalInventory`
- `lain/mods/cos/impl/network/payload/PayloadSetSkinArmor`
- `lain/mods/cos/impl/network/ModPayloads`

