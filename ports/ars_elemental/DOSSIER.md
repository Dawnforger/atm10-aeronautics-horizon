# Dossier: Ars Elemental (`ars_elemental`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/ars_elemental-1.21.1-0.7.10.4.jar`
- **SHA-512:** `2fe0ec56a0f67c466e6f8fe4c83c93075eb79b32262baef5a0f98b8474d9b3707fd0c0ad1e7b6c63e64a4f3ddd3a3da3eb4cc8ea5ad9052def21cc2d238a7278`
- **Size:** 2,273,778 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** GNU Lesser General Public License v3.0 → **Policy:** `ARR_USE_JAR`
- **Authors:** Alexthw
- **URL:** https://www.curseforge.com/minecraft/mc-mods/ars-elemental-elemental-spell-foci
- **Dependencies:** ars_creo, ars_nouveau
- **Totals:** 353 classes, 31 blockstates, 172 item models, 668 en_us lang keys

## Description

This Ars Nouveau add-on is about the Elemental Schools. More spell foci and equips, powering up one of the elemental schools, as well as new glyphs and hidden combos.

## License Rule (MANDATORY)

This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.
Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.

## Data Inventory (`data/`)

- **`data/allthearcanistgear/`**: `tags`: 4
- **`data/ars_additions/`**: `tags`: 2
- **`data/ars_elemental/`**: `recipe`: 182, `worldgen`: 56, `loot_table`: 29, `tags`: 21, `advancement`: 17, `damage_type`: 6, `curios`: 4, `neoforge`: 4, `enchantment`: 2, `trophies`: 2, `structure`: 1
- **`data/ars_nouveau/`**: `advancement`: 21, `tags`: 14
- **`data/botany_pots/`**: `recipe`: 1
- **`data/c/`**: `tags`: 12
- **`data/cobblemon/`**: `tags`: 2
- **`data/curios/`**: `tags`: 3
- **`data/minecraft/`**: `tags`: 45
- **`data/neoforge/`**: `tags`: 2, `data_maps`: 1
- **`data/sauce/`**: `tags`: 3
- **`data/sereneseasons/`**: `tags`: 1

## Asset Inventory (`assets/`)

- **`assets/ars_arsenal/`**: `textures`: 18, `geo`: 4
- **`assets/ars_elemental/`**: `textures`: 242, `models`: 225, `blockstates`: 31, `geo`: 18, `lang`: 15, `animations`: 5, `particles`: 4
- **`assets/ars_nouveau/`**: `textures`: 84, `geo`: 8, `patchouli_books`: 2
- **`assets/curios/`**: `textures`: 2
- **`assets/minecraft/`**: `optifine`: 1

## Recipe Types

- `sauce:armor_upgrade`: 48
- `ars_nouveau:glyph`: 39
- `ars_nouveau:enchanting_apparatus`: 30
- `ars_nouveau:imbuement`: 16
- `minecraft:crafting_shapeless`: 13
- `ars_nouveau:caster_tome`: 12
- `ars_elemental:head_cut`: 5
- `jeed:effect_provider`: 5
- `minecraft:crafting_shaped`: 4
- `ars_nouveau:enchantment`: 4
- `ars_nouveau:crush`: 3
- `ars_nouveau:dye`: 2
- `ars_elemental:netherite_upgrade`: 1
- `botanypots:crop`: 1

## Top Java Packages

- `alexthw.ars_elemental.common.glyphs` (34 classes)
- `alexthw.ars_elemental.datagen` (28 classes)
- `alexthw.ars_elemental.client` (26 classes)
- `alexthw.ars_elemental.common.entity.ai` (16 classes)
- `alexthw.ars_elemental.mixin` (16 classes)
- `alexthw.ars_elemental.registry` (16 classes)
- `alexthw.ars_elemental.common.items.armor` (15 classes)
- `alexthw.ars_elemental.common.mob_effects` (14 classes)
- `alexthw.ars_elemental.common.blocks.prism` (13 classes)
- `alexthw.ars_elemental.common.entity.summon` (13 classes)
- `alexthw.ars_elemental.common.blocks.relays` (12 classes)
- `alexthw.ars_elemental` (10 classes)
- `alexthw.ars_elemental.common.entity` (10 classes)
- `alexthw.ars_elemental.common.entity.spells` (10 classes)
- `alexthw.ars_elemental.common.entity.mages` (8 classes)
- `alexthw.ars_elemental.world` (8 classes)
- `alexthw.ars_elemental.common.items.bangles` (7 classes)
- `alexthw.ars_elemental.common.items` (7 classes)
- `alexthw.ars_elemental.common.entity.familiars` (6 classes)
- `alexthw.ars_elemental.common.glyphs.filters` (6 classes)

## Key Java Classes (Sample)

### events
- `alexthw/ars_elemental/client/ClientEvents`
- `alexthw/ars_elemental/client/FireEffectHandler`
- `alexthw/ars_elemental/ConfigHandler`
- `alexthw/ars_elemental/documentation/DocumentationEvents`
- `alexthw/ars_elemental/event/DamageEvents`
- `alexthw/ars_elemental/event/Events`
- `alexthw/ars_elemental/event/GlyphEvents`
- `alexthw/ars_elemental/event/ShieldEvents`
- `alexthw/ars_elemental/event/SummonEvents`
- `alexthw/ars_elemental/mixin/ChillingPerkMixin`
- `alexthw/ars_elemental/mixin/CutMixin`
- `alexthw/ars_elemental/mixin/DynamicLightMixin`
- `alexthw/ars_elemental/mixin/EntityRenderDispatcherMixin`
- `alexthw/ars_elemental/mixin/EvaporateMixin`
- `alexthw/ars_elemental/mixin/FlareMixin`
- `alexthw/ars_elemental/mixin/FoxInvoker`
- `alexthw/ars_elemental/mixin/GrowMixin`
- `alexthw/ars_elemental/mixin/ItemEntityMixin`
- `alexthw/ars_elemental/mixin/KindlingPerkMixin`
- `alexthw/ars_elemental/mixin/LightningMixin`
- `alexthw/ars_elemental/mixin/LivingEntityMixin`
- `alexthw/ars_elemental/mixin/RitualAwakeningMixin`
- `alexthw/ars_elemental/mixin/ServerLevelMixin`
- `alexthw/ars_elemental/mixin/SpellBookTextureMixin`
- `alexthw/ars_elemental/mixin/ZombieInvoker`

### entities
- `alexthw/ars_elemental/common/entity/ai/CastGoal`
- `alexthw/ars_elemental/common/entity/ai/ComboCastGoal`
- `alexthw/ars_elemental/common/entity/ai/DolphinJumpGoal`
- `alexthw/ars_elemental/common/entity/ai/FireCannonGoal`
- `alexthw/ars_elemental/common/entity/ai/FollowBoatGoalM`
- `alexthw/ars_elemental/common/entity/ai/FollowOwnerGoal`
- `alexthw/ars_elemental/common/entity/ai/HealSelfCastGoal`
- `alexthw/ars_elemental/common/entity/ai/HijackTurretGoal`
- `alexthw/ars_elemental/common/entity/ai/HoverAroundTargetGoal`
- `alexthw/ars_elemental/common/entity/ai/HybridStrollGoal`
- `alexthw/ars_elemental/common/entity/ai/MageProjCastingGoal`
- `alexthw/ars_elemental/common/entity/ai/MermaidAi`
- `alexthw/ars_elemental/common/entity/ai/MermaidChannelGoal`
- `alexthw/ars_elemental/common/entity/ai/MermaidJump`
- `alexthw/ars_elemental/common/entity/ai/ProjCastingGoal`
- `alexthw/ars_elemental/common/entity/ai/SelfCastGoal`
- `alexthw/ars_elemental/common/entity/EntityAttributes`
- `alexthw/ars_elemental/common/entity/familiars/FirenandoFamiliar`
- `alexthw/ars_elemental/common/entity/familiars/FirenandoHolder`
- `alexthw/ars_elemental/common/entity/familiars/FlashjackFamiliar`
- `alexthw/ars_elemental/common/entity/familiars/FlashjackHolder`
- `alexthw/ars_elemental/common/entity/familiars/MermaidFamiliar`
- `alexthw/ars_elemental/common/entity/familiars/MermaidHolder`
- `alexthw/ars_elemental/common/entity/FirenandoEntity`
- `alexthw/ars_elemental/common/entity/FlashjackEntity`

### config
- `alexthw/ars_elemental/ConfigHandler`
- `alexthw/ars_elemental/recipe/ConfigCondition`

### network
- `alexthw/ars_elemental/network/DischargeEffectPacket`
- `alexthw/ars_elemental/network/NetworkManager`
- `alexthw/ars_elemental/network/OpenCurioBagPacket`

### recipes
- `alexthw/ars_elemental/recipe/ConfigCondition`
- `alexthw/ars_elemental/recipe/HeadCutRecipe`
- `alexthw/ars_elemental/recipe/jei/JeiElementalPlugin`
- `alexthw/ars_elemental/recipe/jei/SpellBookUpgradeRecipeCategory`
- `alexthw/ars_elemental/recipe/NetheriteUpgradeRecipe`

### items
- `alexthw/ars_elemental/registry/ModItems`

## Nested JarJar Modules

- `META-INF/jarjar/sauce-1.21.1-0.0.61.100.jar` — `sauce` (108 classes, license: GNU Lesser General Public License v3.0)

