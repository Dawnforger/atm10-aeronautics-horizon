# Dossier: TrashSlot (`trashslot`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/trashslot-neoforge-1.21.1-21.1.11.jar`
- **SHA-512:** `8e56e3bd91536a3393500c32badcfb43912bc2a262e2d98348e38fe25604973c23e3923c041903b0f64252e5ff3a6ef43e333f71b4c31b127de8c51014dbf9cc`
- **Size:** 77,535 bytes
- **Loader:** neoforge | **Version:** 21.1.11
- **License:** All Rights Reserved → **Policy:** `ARR_USE_JAR`
- **Authors:** BlayTheNinth
- **URL:** https://mods.twelveiterations.com/minecraft/trashslot
- **Dependencies:** balm
- **Totals:** 47 classes, 0 blockstates, 0 item models, 24 en_us lang keys

## Description

Adds a trash slot to the inventory screen that allows deletion of unwanted items.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Asset Inventory (`assets/`)

- **`assets/trashslot/`**: `lang`: 12, `textures`: 2

## Top Java Packages

- `net.blay09.mods.trashslot.api` (12 classes)
- `net.blay09.mods.trashslot.client` (10 classes)
- `net.blay09.mods.trashslot` (8 classes)
- `net.blay09.mods.trashslot.network` (4 classes)
- `net.blay09.mods.trashslot.client.deletion` (3 classes)
- `net.blay09.mods.trashslot.client.gui.layout` (3 classes)
- `net.blay09.mods.trashslot.client.gui` (2 classes)
- `net.blay09.mods.trashslot.config` (2 classes)
- `net.blay09.mods.trashslot.compat` (2 classes)
- `net.blay09.mods.trashslot.tag` (1 classes)

## Key Java Classes (Sample)

### events
- `net/blay09/mods/trashslot/client/TrashSlotGuiHandler`
- `net/blay09/mods/trashslot/api/ItemUntrashedEvent`
- `net/blay09/mods/trashslot/api/TrashSlotEmptiedEvent`
- `net/blay09/mods/trashslot/api/ItemTrashedEvent`

### menus_screens
- `net/blay09/mods/trashslot/client/gui/layout/ChestContainerLayout`
- `net/blay09/mods/trashslot/client/gui/layout/SimpleGuiContainerLayout`
- `net/blay09/mods/trashslot/client/gui/TrashSlotComponent`

### config
- `net/blay09/mods/trashslot/config/TrashSlotConfig`
- `net/blay09/mods/trashslot/config/TrashSlotConfigData`

### network
- `net/blay09/mods/trashslot/network/MessageDeleteFromSlot`
- `net/blay09/mods/trashslot/network/MessageTrashSlotContent`
- `net/blay09/mods/trashslot/network/MessageTrashSlotClick`
- `net/blay09/mods/trashslot/network/ModNetworking`

