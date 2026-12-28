# Dossier: L_Ender's Cataclysm 1.21.1 (`cataclysm`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/L_Ender's Cataclysm 1.21.1-3.33.jar`
- **SHA-512:** `289f6e8364a6e432f34803a47cff8381899a1df0fdc675170323b43fd1c09579b1320d8b4e0de5df65c609b738d450c13c89e240d6d79f607888da26b7724947`
- **Size:** 73,375,667 bytes
- **Loader:** neoforge | **Version:** 3.33
- **License:** All assets of The Cataclysm are unlicensed and all rights are reserved to them by MCL_Ender. The source code CC BY-NC-ND 4.0 license → **Policy:** `ARR_USE_JAR`
- **Authors:** L_Ender
- **URL:** -
- **Dependencies:** curios, lionfishapi
- **Totals:** 1313 classes, 138 blockstates, 301 item models, 735 en_us lang keys

## Description

https://www.curseforge.com/minecraft/texture-packs/cataclysmic-tunes

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/alexscaves/`**: `tags`: 5
- **`data/c/`**: `tags`: 10
- **`data/cataclysm/`**: `recipe`: 210, `structure`: 188, `loot_table`: 168, `worldgen`: 126, `tags`: 79, `advancement`: 21, `damage_type`: 15, `weapon_attributes`: 10, `jukebox_song`: 9, `curios`: 6, `trim_material`: 4, `neoforge`: 2
- **`data/curios/`**: `tags`: 7
- **`data/iceandfire/`**: `tags`: 2
- **`data/minecraft/`**: `tags`: 59

## Asset Inventory (`assets/`)

- **`assets/cataclysm/`**: `textures`: 802, `models`: 537, `sounds`: 232, `blockstates`: 138, `particles`: 43, `lang`: 19, `sounds.json`: 1
- **`assets/minecraft/`**: `atlases`: 2

## Recipe Types

- `minecraft:crafting_shaped`: 104
- `minecraft:stonecutting`: 72
- `minecraft:crafting_shapeless`: 12
- `minecraft:smithing_transform`: 9
- `cataclysm:weapon_fusion`: 8
- `minecraft:smelting`: 2
- `minecraft:blasting`: 2
- `cataclysm:amethyst_bless`: 1

## Top Java Packages

- `com.github.L_Ender.cataclysm.config` (115 classes)
- `com.github.L_Ender.cataclysm.client.render.entity` (97 classes)
- `com.github.L_Ender.cataclysm.client.particle` (88 classes)
- `com.github.L_Ender.cataclysm.client.model.entity` (70 classes)
- `com.github.L_Ender.cataclysm.items` (58 classes)
- `com.github.L_Ender.cataclysm.entity.projectile` (49 classes)
- `com.github.L_Ender.cataclysm.init` (48 classes)
- `com.github.L_Ender.cataclysm.entity.AnimationMonster.BossMonsters` (46 classes)
- `com.github.L_Ender.cataclysm.client.render.layer` (44 classes)
- `com.github.L_Ender.cataclysm.entity.InternalAnimationMonster` (38 classes)
- `com.github.L_Ender.cataclysm.entity.InternalAnimationMonster.AcropolisMonsters` (37 classes)
- `com.github.L_Ender.cataclysm.client.animation` (34 classes)
- `com.github.L_Ender.cataclysm.entity.AnimationMonster.BossMonsters.The_Leviathan` (34 classes)
- `com.github.L_Ender.cataclysm.entity.Deepling` (34 classes)
- `com.github.L_Ender.cataclysm.blocks` (31 classes)
- `com.github.L_Ender.cataclysm.client.model.item` (23 classes)
- `com.github.L_Ender.cataclysm.client.particle.Options` (23 classes)
- `com.github.L_Ender.cataclysm.message` (23 classes)
- `com.github.L_Ender.cataclysm.entity.InternalAnimationMonster.IABossMonsters.Scylla` (21 classes)
- `com.github.L_Ender.cataclysm.client.render.etc` (20 classes)

## Key Java Classes (Sample)

### block_entities
- `com/github/L_Ender/cataclysm/blockentities/Cataclysm_Skull_BlockEntity`
- `com/github/L_Ender/cataclysm/blockentities/Door_Of_Seal_BlockEntity`
- `com/github/L_Ender/cataclysm/client/render/blockentity/Boss_Respawn_Spawn_Renderer`
- `com/github/L_Ender/cataclysm/client/render/blockentity/Cataclysm_Skull_Block_Renderer`
- `com/github/L_Ender/cataclysm/client/render/blockentity/Cursed_Tombstone_Renderer`
- `com/github/L_Ender/cataclysm/client/render/blockentity/Door_Of_Seal_Renderer`
- `com/github/L_Ender/cataclysm/client/render/blockentity/Goddess_Statue_Renderer`
- `com/github/L_Ender/cataclysm/client/render/blockentity/RendererAbyssal_Egg`
- `com/github/L_Ender/cataclysm/client/render/blockentity/RendererAltar_of_Abyss`
- `com/github/L_Ender/cataclysm/client/render/blockentity/RendererAltar_of_Amethyst`
- `com/github/L_Ender/cataclysm/client/render/blockentity/RendererAltar_of_Fire`
- `com/github/L_Ender/cataclysm/client/render/blockentity/RendererAltar_of_Void`
- `com/github/L_Ender/cataclysm/client/render/blockentity/RendererEMP`
- `com/github/L_Ender/cataclysm/client/render/blockentity/RendererMechanical_fusion_anvil`

### events
- `com/github/L_Ender/cataclysm/client/event/CameraZoomManager`
- `com/github/L_Ender/cataclysm/client/event/ClientEvent`
- `com/github/L_Ender/cataclysm/client/event/ClientSetup`
- `com/github/L_Ender/cataclysm/client/event/EventPosePlayerHand`
- `com/github/L_Ender/cataclysm/event/ServerEventHandler`
- `com/github/L_Ender/cataclysm/mixin/accessor/BeardifierAccessor`
- `com/github/L_Ender/cataclysm/mixin/accessor/BoundingBoxAccessor`
- `com/github/L_Ender/cataclysm/mixin/accessor/FeaturePoolElementAccessor`
- `com/github/L_Ender/cataclysm/mixin/accessor/ListPoolElementAccessor`
- `com/github/L_Ender/cataclysm/mixin/accessor/LivingEntityRendererAccessor`
- `com/github/L_Ender/cataclysm/mixin/accessor/SinglePoolElementAccessor`
- `com/github/L_Ender/cataclysm/mixin/accessor/StructureManagerAccessor`
- `com/github/L_Ender/cataclysm/mixin/accessor/StructureProcessorAccessor`
- `com/github/L_Ender/cataclysm/mixin/accessor/StructureTemplatePoolAccessor`
- `com/github/L_Ender/cataclysm/mixin/Client/HumanoidArmorLayerMixin`
- `com/github/L_Ender/cataclysm/mixin/Client/HumanoidModelMixin`
- `com/github/L_Ender/cataclysm/mixin/FoodDataMixin`
- `com/github/L_Ender/cataclysm/mixin/ItemMixin`
- `com/github/L_Ender/cataclysm/mixin/LivingEntityMixin`
- `com/github/L_Ender/cataclysm/mixin/NoBasaltColumnsInStructuresMixin`
- `com/github/L_Ender/cataclysm/mixin/NoDeltasInStructuresMixin`
- `com/github/L_Ender/cataclysm/mixin/NoGeodeInStructuresMixin`
- `com/github/L_Ender/cataclysm/mixin/NoLakesInStructuresMixin`
- `com/github/L_Ender/cataclysm/mixin/NoMagmaBlockInStructuresMixin`
- `com/github/L_Ender/cataclysm/mixin/NoMultifaceGrowthFeatureInStructuresMixin`

### menus_screens
- `com/github/L_Ender/cataclysm/client/gui/CustomBossBar`
- `com/github/L_Ender/cataclysm/client/gui/GUIWeponfusion`
- `com/github/L_Ender/cataclysm/client/gui/MinistrosityInventoryScreen`

### blocks
- `com/github/L_Ender/cataclysm/client/model/block/Abyssal_Egg_Model`
- `com/github/L_Ender/cataclysm/client/model/block/Altar_of_Abyss_Model`
- `com/github/L_Ender/cataclysm/client/model/block/Altar_of_Amethyst_Model`
- `com/github/L_Ender/cataclysm/client/model/block/Altar_of_Fire_Model`
- `com/github/L_Ender/cataclysm/client/model/block/Altar_of_Void_Model`
- `com/github/L_Ender/cataclysm/client/model/block/AptrgangrHeadModel`
- `com/github/L_Ender/cataclysm/client/model/block/Boss_Respawn_Spawner_Model`
- `com/github/L_Ender/cataclysm/client/model/block/Cursed_Tombstone_Model`
- `com/github/L_Ender/cataclysm/client/model/block/Door_Of_Seal_Model`
- `com/github/L_Ender/cataclysm/client/model/block/DraugrHeadModel`
- `com/github/L_Ender/cataclysm/client/model/block/EMP_Model`
- `com/github/L_Ender/cataclysm/client/model/block/Goddess_Statue_Model`
- `com/github/L_Ender/cataclysm/client/model/block/KobolediatorHeadModel`
- `com/github/L_Ender/cataclysm/client/model/block/Mechanical_Anvil_Model`
- `com/github/L_Ender/cataclysm/init/ModBlocks`

### entities
- `com/github/L_Ender/cataclysm/client/model/entity/Abyss_Blast_Portal_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Abyss_Mine_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Amethyst_Cluster_Projectile_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Amethyst_Crab_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Ancient_Desert_Stele_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Ancient_Remnant_Rework_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Aptrgangr_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Axe_Blade_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Ceraunus_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Cindaria_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Clawdian_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Coralssus_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Coral_Bardiche_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Coral_Golem_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Coral_Spear_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Cursed_Sandstorm_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Deepling_Angler_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Deepling_Brute_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Deepling_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Deepling_Priest_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Deepling_Warlock_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Draugr_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Drowned_Host_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Elemental_Spear_Model`
- `com/github/L_Ender/cataclysm/client/model/entity/Elite_Draugr_Model`

### items
- `com/github/L_Ender/cataclysm/client/model/item/Ancient_Spear_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Astrape_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Azure_Sea_Shield_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Black_Steel_Targe_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Brontes_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Bulwark_of_the_flame_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Ceraunus_Item_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Belt_Of_Beginner_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Belt_Of_Monstrosity_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Berserker_Soul_Amulet_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Blazing_Grips_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Chitin_Claw_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Sandstorm_In_A_BottleModel`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Sticky_Gloves_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Sturdy_Boots_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Unbreakable_Skull_Model`
- `com/github/L_Ender/cataclysm/client/model/item/CuriosModel/Vitality_Ankh_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Cursed_Bow_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Gauntlet_of_Bulwark_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Gauntlet_of_Guard_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Gauntlet_of_Maelstrom_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Incinerator_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Infernal_Forge_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Laser_Gatling_Model`
- `com/github/L_Ender/cataclysm/client/model/item/Lightning_Spear_Model`

### config
- `com/github/L_Ender/cataclysm/config/ClientConfig`
- `com/github/L_Ender/cataclysm/config/CMClientConfig`
- `com/github/L_Ender/cataclysm/config/CMCommonConfig`
- `com/github/L_Ender/cataclysm/config/CommonConfig`
- `com/github/L_Ender/cataclysm/config/ConfigHolder`

