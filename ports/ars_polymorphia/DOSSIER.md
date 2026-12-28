# Dossier: Ars Polymorphia (`ars_polymorphia`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ars_polymorphia-1.0.3.jar`
- **SHA-512:** `5b49c363403efdb2759daed8bc000e33e5c56abbe7ed34acca5c3327504e28628314fd4cd5b04bee6cec6811a44ffac748c69762068c5a76e39f312671ed2de4`
- **Size:** 20,201 bytes
- **Loader:** neoforge | **Version:** 1.0.3
- **License:** GNU LGPL 3.0 → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Qther
- **URL:** https://github.com/Vonr/Ars-Polymorphia
- **Dependencies:** ars_nouveau, polymorph
- **Totals:** 11 classes, 0 blockstates, 0 item models, 0 en_us lang keys

## Description

Adds Polymorph support for Ars Nouveau's Storage Lecterns.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Asset Inventory (`assets/`)

- **`assets/ars_polymorphia/`**: `textures`: 6

## Top Java Packages

- `dev.qther.ars_polymorphia.mixin` (5 classes)
- `dev.qther.ars_polymorphia.polymorph` (2 classes)
- `dev.qther.ars_polymorphia.packets` (2 classes)
- `dev.qther.ars_polymorphia.packets.serverbound` (1 classes)
- `dev.qther.ars_polymorphia` (1 classes)

## Key Java Classes (Sample)

### network
- `dev/qther/ars_polymorphia/packets/serverbound/PacketResetCraftingResult`
- `dev/qther/ars_polymorphia/packets/APNetworking`

### events
- `dev/qther/ars_polymorphia/mixin/CraftingLecternTileAccessor`
- `dev/qther/ars_polymorphia/mixin/StorageTerminalMenuAccessor`
- `dev/qther/ars_polymorphia/mixin/CraftingTerminalMenuAccessor`
- `dev/qther/ars_polymorphia/mixin/CraftingLecternTileMixin`
- `dev/qther/ars_polymorphia/mixin/CraftingTerminalScreenMixin`

