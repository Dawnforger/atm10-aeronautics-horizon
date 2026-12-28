# Dossier: Apotheosis (`apotheosis`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/Apotheosis-1.21.1-8.9.0.jar`
- **SHA-512:** `b3022bc31f4e9f99d298c36486e09cad308d4aa87e2aa65a341809aeca41f0067e744086768884959036a46685d4c0babc4274600884ad8962fe9d080d8ef3ee`
- **Size:** 7,184,314 bytes
- **Loader:** neoforge | **Version:** 8.9.0
- **License:** MIT License (code) / All Rights Reserved (assets) → **Policy:** `ARR_USE_JAR`
- **Authors:** Shadows_of_Fire
- **URL:** https://www.curseforge.com/minecraft/mc-mods/apotheosis
- **Dependencies:** apothic_attributes, apothic_enchanting, apothic_spawners, curios, gateways, placebo
- **Totals:** 556 classes, 8 blockstates, 78 item models, 802 en_us lang keys

## Description

All things that should have been

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/apotheosis/`**: `recipe`: 144, `affixes`: 99, `affix_loot_entries`: 96, `gear_sets`: 48, `wanderer_trades`: 36, `apothic_invaders`: 31, `tier_augments`: 27, `gems`: 23, `worldgen`: 19, `loot_table`: 14, `tags`: 14, `advancement`: 11, `rogue_spawners`: 9, `loot_modifiers`: 6, `neoforge`: 6, `gateways`: 5, `painting_variant`: 5, `rarities`: 5, `structure`: 5, `apothic_elites`: 4, `jukebox_song`: 3, `damage_type`: 2, `data_maps`: 2, `apothic_augments`: 1, `patchouli_books`: 1, `purity_weights`: 1, `rarity_override`: 1
- **`data/apothic_enchanting/`**: `tags`: 1
- **`data/apothic_spawners/`**: `recipe`: 32, `loot_table`: 1
- **`data/curios/`**: `tags`: 1
- **`data/minecraft/`**: `tags`: 6
- **`data/neoforge/`**: `loot_modifiers`: 1, `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/apotheosis/`**: `patchouli_books`: 708, `textures`: 165, `models`: 88, `lang`: 12, `sounds`: 10, `blockstates`: 8, `shaders`: 3, `sounds.json`: 1, `particles`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 40
- `apotheosis:malice`: 33
- `apotheosis:salvaging`: 29
- `apotheosis:sized_upgrade_recipe`: 27
- `apothic_spawners:spawner_modifier`: 26
- `apotheosis:purity_upgrade`: 5
- `apotheosis:reforging`: 5
- `apothic_enchanting:infusion`: 2
- `minecraft:crafting_shapeless`: 1
- `apotheosis:potion_charm_crafting`: 1
- `apotheosis:add_sockets`: 1
- `apotheosis:socketing`: 1
- `apotheosis:supremacy`: 1
- `apotheosis:unnaming`: 1
- `apotheosis:withdrawal`: 1
- `apothic_enchanting:keep_nbt_infusion`: 1
- `apotheosis:potion_charm_infusion`: 1

## Top Java Packages

- `dev.shadowsoffire.apotheosis.affix.effect` (37 classes)
- `dev.shadowsoffire.apotheosis.data` (36 classes)
- `dev.shadowsoffire.apotheosis` (35 classes)
- `dev.shadowsoffire.apotheosis.util` (32 classes)
- `dev.shadowsoffire.apotheosis.client` (31 classes)
- `dev.shadowsoffire.apotheosis.loot` (26 classes)
- `dev.shadowsoffire.apotheosis.mobs.util` (24 classes)
- `dev.shadowsoffire.apotheosis.compat.jei` (20 classes)
- `dev.shadowsoffire.apotheosis.affix` (19 classes)
- `dev.shadowsoffire.apotheosis.socket.gem.bonus` (19 classes)
- `dev.shadowsoffire.apotheosis.mixin` (18 classes)
- `dev.shadowsoffire.apotheosis.socket.gem.storage` (18 classes)
- `dev.shadowsoffire.apotheosis.socket.gem.bonus.special` (16 classes)
- `dev.shadowsoffire.apotheosis.net` (15 classes)
- `dev.shadowsoffire.apotheosis.socket.gem` (14 classes)
- `dev.shadowsoffire.apotheosis.tiers` (13 classes)
- `dev.shadowsoffire.apotheosis.affix.augmenting` (12 classes)
- `dev.shadowsoffire.apotheosis.socket.gem.cutting` (11 classes)
- `dev.shadowsoffire.apotheosis.affix.reforging` (10 classes)
- `dev.shadowsoffire.apotheosis.affix.salvaging` (10 classes)

## Key Java Classes (Sample)

### network
- `dev/shadowsoffire/apotheosis/net/AttributeTogglesPayload`
- `dev/shadowsoffire/apotheosis/net/BossSpawnPayload`
- `dev/shadowsoffire/apotheosis/net/GemCaseSelectPayload`
- `dev/shadowsoffire/apotheosis/net/LinkItemToChatPayload`
- `dev/shadowsoffire/apotheosis/net/RadialStatePayload`
- `dev/shadowsoffire/apotheosis/net/RerollResultPayload`
- `dev/shadowsoffire/apotheosis/net/WorldTierPayload`

### config
- `dev/shadowsoffire/apotheosis/AdventureConfig`
- `dev/shadowsoffire/apotheosis/gen/SuccessChanceFeatureConfig`

### events
- `dev/shadowsoffire/apotheosis/AdventureEvents`
- `dev/shadowsoffire/apotheosis/event/CanSocketGemEvent`
- `dev/shadowsoffire/apotheosis/event/GetItemSocketsEvent`
- `dev/shadowsoffire/apotheosis/event/ItemSocketingEvent`
- `dev/shadowsoffire/apotheosis/mixin/AbstractSkeletonMixin`
- `dev/shadowsoffire/apotheosis/mixin/AnyHolderSetMixin`
- `dev/shadowsoffire/apotheosis/mixin/AttributeInstanceMixin`
- `dev/shadowsoffire/apotheosis/mixin/BaseSpawnerAccessor`
- `dev/shadowsoffire/apotheosis/mixin/DamageSourceMixin`
- `dev/shadowsoffire/apotheosis/mixin/EnchantmentHelperMixin`
- `dev/shadowsoffire/apotheosis/mixin/EndDragonFightMixin`
- `dev/shadowsoffire/apotheosis/mixin/EntityMixin`
- `dev/shadowsoffire/apotheosis/mixin/GLMProviderMixin`
- `dev/shadowsoffire/apotheosis/mixin/GoldToolsHaveFortuneModuleMixin`
- `dev/shadowsoffire/apotheosis/mixin/ItemStackMixin`
- `dev/shadowsoffire/apotheosis/mixin/LivingEntityInvoker`
- `dev/shadowsoffire/apotheosis/mixin/LivingEntityMixin`
- `dev/shadowsoffire/apotheosis/mixin/MHFMixinLivingEntity`
- `dev/shadowsoffire/apotheosis/mixin/MobMixin`
- `dev/shadowsoffire/apotheosis/mixin/SmithingMenuMixin`
- `dev/shadowsoffire/apotheosis/mixin/WandererSpawnerMixin`
- `dev/shadowsoffire/apotheosis/mixin/WitherSkullBlockMixin`
- `dev/shadowsoffire/apotheosis/mixin/client/EntityRendererMixin`
- `dev/shadowsoffire/apotheosis/mixin/client/GuiGraphicsAccessor`
- `dev/shadowsoffire/apotheosis/mixin/client/GuiMixin`

### blocks

### items
- `dev/shadowsoffire/apotheosis/item/BossSummonerItem`
- `dev/shadowsoffire/apotheosis/item/GlowyItem`
- `dev/shadowsoffire/apotheosis/item/PotionCharmItem`
- `dev/shadowsoffire/apotheosis/item/SpawnerChainItem`
- `dev/shadowsoffire/apotheosis/item/TooltipItem`

### commands
- `dev/shadowsoffire/apotheosis/commands/AffixCommand`
- `dev/shadowsoffire/apotheosis/commands/BossCommand`
- `dev/shadowsoffire/apotheosis/commands/CategoryCheckCommand`
- `dev/shadowsoffire/apotheosis/commands/DebugWeightCommand`
- `dev/shadowsoffire/apotheosis/commands/GemCommand`
- `dev/shadowsoffire/apotheosis/commands/RarityCommand`
- `dev/shadowsoffire/apotheosis/commands/ReforgeCommand`
- `dev/shadowsoffire/apotheosis/commands/SocketCommand`
- `dev/shadowsoffire/apotheosis/commands/WorldTierCommand`

### recipes
- `dev/shadowsoffire/apotheosis/recipe/MaliceRecipe`
- `dev/shadowsoffire/apotheosis/recipe/PotionCharmRecipe`
- `dev/shadowsoffire/apotheosis/recipe/SupremacyRecipe`

