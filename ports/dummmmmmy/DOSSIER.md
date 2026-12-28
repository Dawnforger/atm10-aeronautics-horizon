# Dossier: MmmMmmMmmMmm (`dummmmmmy`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/dummmmmmy-1.21-2.1.2-neoforge.jar`
- **SHA-512:** `822fb8cfb22fb64893f3ac9000e6c68f49ffdc2816161bca7b06db6b51d0e6839f2a20ce36cb36518519ec01a04f4f852fe8c253da3020836f99f8bf4fa55609`
- **Size:** 215,883 bytes
- **Loader:** neoforge | **Version:** 1.21-2.1.2
- **License:** Supplementaries Team License v.1.5 → **Policy:** `ARR_USE_JAR`
- **Authors:** Mehvahdjukaar, Bonusboni, Gooigipunch, Plantkillable
- **URL:** https://github.com/MehVahdJukaar/DuMmmMmmy/issues
- **Dependencies:** moonlight
- **Totals:** 45 classes, 0 blockstates, 1 item models, 53 en_us lang keys

## Description

Don't hurt me pls :S

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/dummmmmmy/`**: `tags`: 9, `damage_type`: 2, `advancements`: 1, `recipe`: 1
- **`data/minecraft/`**: `tags`: 2

## Asset Inventory (`assets/`)

- **`assets/dummmmmmy/`**: `lang`: 14, `textures`: 10, `particles`: 2, `sounds.json`: 1, `models`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 1

## Top Java Packages

- `net.mehvahdjukaar.dummmmmmy.client` (13 classes)
- `net.mehvahdjukaar.dummmmmmy.configs` (9 classes)
- `net.mehvahdjukaar.dummmmmmy.common` (7 classes)
- `net.mehvahdjukaar.dummmmmmy.mixins` (6 classes)
- `net.mehvahdjukaar.dummmmmmy` (4 classes)
- `net.mehvahdjukaar.dummmmmmy.network` (3 classes)
- `net.mehvahdjukaar.dummmmmmy.platform` (2 classes)
- `net.mehvahdjukaar.dummmmmmy.compat` (1 classes)

## Key Java Classes (Sample)

### events
- `net/mehvahdjukaar/dummmmmmy/common/ModEvents`
- `net/mehvahdjukaar/dummmmmmy/mixins/ArmorStandFIxMixin`
- `net/mehvahdjukaar/dummmmmmy/mixins/EnchantmentMixin`
- `net/mehvahdjukaar/dummmmmmy/mixins/LivingEntityMixin`
- `net/mehvahdjukaar/dummmmmmy/mixins/PlayerMixin`
- `net/mehvahdjukaar/dummmmmmy/mixins/SwordItemMixin`
- `net/mehvahdjukaar/dummmmmmy/mixins/ToolItemMixin`

### config
- `net/mehvahdjukaar/dummmmmmy/configs/ClientConfigs`
- `net/mehvahdjukaar/dummmmmmy/configs/CommonConfigs`
- `net/mehvahdjukaar/dummmmmmy/configs/CritMode`

### network
- `net/mehvahdjukaar/dummmmmmy/network/ClientBoundDamageNumberMessage`
- `net/mehvahdjukaar/dummmmmmy/network/ClientBoundUpdateAnimationMessage`
- `net/mehvahdjukaar/dummmmmmy/network/ModMessages`

