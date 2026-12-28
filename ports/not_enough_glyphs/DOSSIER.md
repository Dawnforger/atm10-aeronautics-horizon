# Dossier: Not Enough Glyphs (`not_enough_glyphs`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/not_enough_glyphs-1.21.1-4.6.2.jar`
- **SHA-512:** `5e91115ba3144f90b5e7d55d75d6fc175d0d6c3a9cc36a53b8989a48fa13532d0efa60952edecb52d5fac3f7b5f1d183cba13f56a2b35cef453b68bd116d021b`
- **Size:** 637,382 bytes
- **Loader:** neoforge | **Version:** ${file.jarVersion}
- **License:** LGPL v2.1+ → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** Alexthw
- **URL:** https://github.com/Alexthw46/NotEnoughGlyphs/issues
- **Dependencies:** ars_elemental, ars_nouveau
- **Totals:** 129 classes, 0 blockstates, 86 item models, 249 en_us lang keys

## Description

A mixed bag of add-ons to make Ars Nouveau spells more flexible, more intelligent, or maybe in a few cases just crazy convoluted combos.
Also includes the spellbinder and its focus threads.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/ars_controle/`**: `recipe`: 1
- **`data/ars_elemental/`**: `recipe`: 4
- **`data/ars_nouveau/`**: `recipe`: 13, `tags`: 1
- **`data/ars_scalaes/`**: `recipe`: 1
- **`data/ars_trinkets/`**: `recipe`: 2
- **`data/arsomega/`**: `recipe`: 8
- **`data/not_enough_glyphs/`**: `recipe`: 16, `tags`: 1
- **`data/toomanyglyphs/`**: `recipe`: 14

## Asset Inventory (`assets/`)

- **`assets/ars_controle/`**: `models`: 1
- **`assets/ars_elemental/`**: `models`: 4
- **`assets/ars_nouveau/`**: `textures`: 54, `models`: 13
- **`assets/ars_scalaes/`**: `models`: 1
- **`assets/ars_trinkets/`**: `models`: 2
- **`assets/arsomega/`**: `models`: 8
- **`assets/not_enough_glyphs/`**: `models`: 45, `textures`: 22, `lang`: 3, `geo`: 2
- **`assets/toomanyglyphs/`**: `models`: 14

## Recipe Types

- `ars_nouveau:glyph`: 44
- `ars_nouveau:enchanting_apparatus`: 14
- `ars_nouveau:dye`: 1

## Top Java Packages

- `alexthw.not_enough_glyphs.common.glyphs.filters` (19 classes)
- `alexthw.not_enough_glyphs.common.glyphs.propagators` (18 classes)
- `alexthw.not_enough_glyphs.common.glyphs.contingency` (15 classes)
- `alexthw.not_enough_glyphs.common.glyphs.effects` (14 classes)
- `alexthw.not_enough_glyphs.common.spell` (12 classes)
- `alexthw.not_enough_glyphs.common.glyphs.forms` (12 classes)
- `alexthw.not_enough_glyphs.init` (9 classes)
- `alexthw.not_enough_glyphs.datagen` (6 classes)
- `alexthw.not_enough_glyphs.common.spellbinder` (6 classes)
- `alexthw.not_enough_glyphs.api.spell_style` (4 classes)
- `alexthw.not_enough_glyphs` (3 classes)
- `alexthw.not_enough_glyphs.client` (3 classes)
- `alexthw.not_enough_glyphs.common.mixin` (3 classes)
- `alexthw.not_enough_glyphs.api` (2 classes)
- `alexthw.not_enough_glyphs.common.network` (2 classes)
- `alexthw.not_enough_glyphs.common.glyphs` (1 classes)

## Key Java Classes (Sample)

### events
- `alexthw/not_enough_glyphs/Events`
- `alexthw/not_enough_glyphs/common/mixin/MixinPlugin`
- `alexthw/not_enough_glyphs/common/mixin/SummoningFocusMixin`
- `alexthw/not_enough_glyphs/common/mixin/ScribesBlockMixin`

### network
- `alexthw/not_enough_glyphs/common/network/OpenSpellBinderPacket`
- `alexthw/not_enough_glyphs/common/network/PacketSetBinderSlot`

## Nested JarJar Modules

- `META-INF/jarjar/sauce-1.21.1-0.0.50.97.jar` — `sauce` (104 classes, license: GNU Lesser General Public License v3.0)

