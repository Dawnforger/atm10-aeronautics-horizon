#!/usr/bin/env python3
"""Generate clean-room mod/assets and mod/data for XyCraft Core.

Asset policy: ARR_USE_JAR
IMPORTANT: We NEVER copy any textures, models, shaders, sounds, settings, or
lang files from the upstream All-Rights-Reserved jar into mod/assets/ or .hmod.
Instead, this script generates:
  - Minimal clean-room procedural 16x16 placeholder PNG textures for the
    `xycraft_core:errored` item and fluid (so they render cleanly standalone).
  - Clean-room Horizon 26.4.1 `data/xycraft_core/horizon/{item,fluid}/` declarations.
  - Clean-room standard tag files matching `xycraft_core`'s registry tags.
  - Clean-room `assets/xycraft_core/{items,models,lang}/` entries.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_DIR = MOD_DIR / "assets"
DATA_DIR = MOD_DIR / "data"


# Superset of the translation keys (identifiers + short UI labels) used by xycraft_core so that
# a mod-layer lang file never shadows tag/config/command keys that the [[jar]] layer provides.
LANG_EN_US: dict[str, str] = {
    "block.xycraft_core.errored": "Errored Fluid",
    "client.xycraft_machines.xynergy.error.distanceSquared": "Nodes are too far apart.",
    "config.client.xycraft_core.actuator_pickup_delay": "Actuator Pickup Delay",
    "config.client.xycraft_core.debug": "Debug Settings",
    "config.client.xycraft_core.debug.show_hidden_recipes": "Show Hidden Recipes",
    "config.client.xycraft_core.debug.show_item_tags": "Show Item Tags",
    "config.client.xycraft_core.debug.show_reload_message": "Show Reload Message",
    "config.client.xycraft_core.visuals": "Visuals",
    "config.client.xycraft_core.visuals.fluid_unit": "Fluid Unit",
    "config.client.xycraft_core.visuals.ui_interpolation_rate": "UI Interpolation Rate",
    "config.server.xycraft_core.energy_paradigm": "Energy Paradigm",
    "description.xycraft.xynergy.consume": "Energy per action: %s",
    "fluid_type.xycraft_core.errored": "Errored Fluid",
    "gui.xycraft.slot.strict": "Strict Mode",
    "gui.xycraft.slot.strict.set": "Use %1$s to toggle Strict Mode",
    "item.xycraft_core.errored": "Errored Item",
    "item.xycraft_core.errored_bucket": "Errored Fluid Bucket",
    "jei.xycraft.recipe.general.requirement.locked": "Unresearched Recipe",
    "key.category.xycraft_core.key_binds": "XyCraft",
    "key.xycraft_core.modifier_key": "Modifier Key",
    "tag.block.c.immovable": "Immovable",
    "tag.block.c.incorrect.quick_pickup": "Incorrect for Quick Pickup",
    "tag.block.c.mineable.quick_pickup": "Mineable Quick Pickup",
    "tag.block.c.mushroom_blocks": "Mushroom Blocks",
    "tag.block.c.ores.aluminum": "Aluminum Ores",
    "tag.block.c.ores.xychorium": "Xychorium Ores",
    "tag.block.c.ores_in_ground.kivi": "Kivi Ores in Ground",
    "tag.block.c.valid_features.dirt": "Valid Dirt Feature",
    "tag.block.xycraft.chorus_stem": "Chorus Fruit Stem",
    "tag.block.xycraft.colored_clouds": "Colored Cloud Blocks",
    "tag.block.xycraft.colors.blue": "XyCraft Blue",
    "tag.block.xycraft.colors.dark": "XyCraft Dark",
    "tag.block.xycraft.colors.green": "XyCraft Green",
    "tag.block.xycraft.colors.light": "XyCraft Light",
    "tag.block.xycraft.colors.red": "XyCraft Red",
    "tag.block.xycraft.connected_textures.ignored_occlusion": "Connected Texture Occlusion Ignored Blocks",
    "tag.block.xycraft.dragon_head": "Dragon Head",
    "tag.block.xycraft.fluid_voids": "Fluid Void",
    "tag.block.xycraft.immune.fabricator": "Fabricator Immune",
    "tag.block.xycraft.immune.void_containment": "Void Container Immune",
    "tag.block.xycraft.kivi_ore_replaceables": "Kivi Ore Replaceables",
    "tag.block.xycraft.multiblock.invalid_face": "Multiblock Invalid Face",
    "tag.block.xycraft.multiblock.invalid_frame": "Multiblock Invalid Frame",
    "tag.block.xycraft.multiblock.invalid_interior": "Multiblock Invalid Interior",
    "tag.block.xycraft.multiblock.tank.invalid_empty": "Tank MultiBlock Invalid Empty",
    "tag.block.xycraft.multiblock.tank.invalid_face": "Tank MultiBlock Invalid Face",
    "tag.block.xycraft.multiblock.tank.invalid_frame": "Tank MultiBlock Invalid Frame",
    "tag.block.xycraft.multiblock.tank.valid_empty": "Tank MultiBlock Valid Empty",
    "tag.block.xycraft.multiblock.tank.valid_face": "Tank MultiBlock Valid Face",
    "tag.block.xycraft.multiblock.tank.valid_frame": "Tank MultiBlock Valid Frame",
    "tag.block.xycraft.multiblock.valid_face": "Multiblock Valid Face",
    "tag.block.xycraft.multiblock.valid_frame": "Multiblock Valid Frame",
    "tag.block.xycraft.multiblock.valid_interior": "Multiblock Valid Interior",
    "tag.block.xycraft.not_vein_mineable": "Not Vein Mineable",
    "tag.block.xycraft.purpur_blocks": "Purpur Blocks",
    "tag.block.xycraft.quick_pickup": "Quick Pickup Blocks",
    "tag.item.c.clumps.aluminum": "Aluminum Clumps",
    "tag.item.c.consumables.prevents_player_death": "Prevents Player Death Consumables",
    "tag.item.c.crystals.aluminum": "Aluminum Crystals",
    "tag.item.c.dirty_dusts.aluminum": "Dirty Aluminum Dusts",
    "tag.item.c.dusts.aluminum": "Aluminum Dusts",
    "tag.item.c.gems.xychorium": "Xychorium Gems",
    "tag.item.c.glass_blocks.aluminum": "Aluminum Glass",
    "tag.item.c.glass_blocks.colored": "Colored Glass",
    "tag.item.c.glass_blocks.glowing": "Glowing Glass",
    "tag.item.c.ingots.aluminum": "Aluminum Ingots",
    "tag.item.c.light_emitters": "Light Emitters",
    "tag.item.c.nuggets.aluminum": "Aluminum Nuggets",
    "tag.item.c.nuggets.brass_like": "Brass-like Nuggets",
    "tag.item.c.nuggets.copper": "Copper Nuggets",
    "tag.item.c.nuggets.osmium": "Osmium Nuggets",
    "tag.item.c.ore_bearing_ground.kivi": "Kivi Ore Bearing Ground",
    "tag.item.c.ores.aluminum": "Aluminum Ores",
    "tag.item.c.ores.xychorium": "Xychorium Ores",
    "tag.item.c.ores_in_ground.kivi": "Kivi Ore In Ground",
    "tag.item.c.plates.aluminum": "Aluminum Plates",
    "tag.item.c.plates.copper": "Copper Plates",
    "tag.item.c.plates.gold": "Gold Plates",
    "tag.item.c.plates.iron": "Iron Plates",
    "tag.item.c.raw_materials.aluminum": "Raw Aluminum",
    "tag.item.c.shards.aluminum": "Aluminum Shards",
    "tag.item.c.storage_blocks.aluminum": "Aluminum Storage Block",
    "tag.item.c.storage_blocks.raw_aluminum": "Raw Aluminum Storage Block",
    "tag.item.c.tools.wrench": "Wrench",
    "tag.item.xycraft.colors.blue": "XyCraft Blue",
    "tag.item.xycraft.colors.dark": "XyCraft Dark",
    "tag.item.xycraft.colors.green": "XyCraft Green",
    "tag.item.xycraft.colors.light": "XyCraft Light",
    "tag.item.xycraft.colors.red": "XyCraft Red",
    "tag.item.xycraft.crafting_groups.aluminum": "Aluminum Group",
    "tag.item.xycraft.crafting_groups.cloud.aluminum": "Aluminum Cloud Group",
    "tag.item.xycraft.crafting_groups.cloud.inverted": "Inverted Cloud Group",
    "tag.item.xycraft.crafting_groups.cloud.kivi": "Kivi Cloud Group",
    "tag.item.xycraft.crafting_groups.kivi": "Kivi Group",
    "tag.item.xycraft.crafting_groups.tuff": "Tuff Group",
    "tag.item.xycraft.groupings.smooth_stone": "Smooth Stone Group",
    "tag.item.xycraft.kivi": "Kivi",
    "tag.item.xycraft.lamps": "Lamps",
    "tag.item.xycraft.plates": "Plates",
    "tag.item.xycraft.ports": "Ports",
    "tag.item.xycraft.synthetic": "Synthetic",
    "tag.item.xycraft.tools.actuator": "Actuator",
    "tag.item.xycraft.tools.quick_pickup": "Quick Pickup Tools",
    "unit.xycraft.xynergy": "%s Xynergy",
    "xycraft.commands.system.enabled": "%s world tick system is now %s",
    "xycraft.commands.system.frequency": "%s frequency is now set to %s tick(s)",
    "xycraft.core.system.finished_reloading": "Reload has finished!",
    "xycraft.warning.experimental": "Experimental: Feature Flag Enabled",
    "xycraft_machines.fluid.errored": "Errored"
}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write an RGBA PNG using only Python stdlib (100% clean-room procedural)."""
    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def gen_checker_texture(
    path: Path,
    c1: tuple[int, int, int, int],
    c2: tuple[int, int, int, int],
    cell: int = 4,
    border: tuple[int, int, int, int] | None = None,
) -> None:
    size = 16
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(size):
        for x in range(size):
            if border is not None and (x == 0 or y == 0 or x == size - 1 or y == size - 1):
                pixels.append(border)
            else:
                alt = ((x // cell) + (y // cell)) % 2 == 0
                pixels.append(c1 if alt else c2)
    write_png_rgba(path, size, size, pixels)


def gen_errored_item_texture(path: Path) -> None:
    """16x16 clean-room framed magenta/slate placeholder icon."""
    size = 16
    transparent = (0, 0, 0, 0)
    frame = (30, 30, 36, 255)
    c1 = (212, 48, 212, 255)
    c2 = (44, 34, 52, 255)
    highlight = (255, 160, 255, 255)
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(size):
        for x in range(size):
            if x < 2 or x > 13 or y < 2 or y > 13:
                pixels.append(transparent)
            elif x == 2 or x == 13 or y == 2 or y == 13:
                pixels.append(frame)
            elif (x == 3 and y == 3) or (x == 12 and y == 12):
                pixels.append(highlight)
            else:
                alt = ((x - 3) // 3 + (y - 3) // 3) % 2 == 0
                pixels.append(c1 if alt else c2)
    write_png_rgba(path, size, size, pixels)


def gen_errored_bucket_texture(path: Path) -> None:
    """16x16 clean-room bucket silhouette filled with magenta placeholder liquid."""
    size = 16
    t = (0, 0, 0, 0)
    rim = (176, 184, 196, 255)
    metal = (128, 136, 148, 255)
    shade = (76, 82, 92, 255)
    liq1 = (224, 60, 224, 255)
    liq2 = (140, 28, 152, 255)
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(size):
        for x in range(size):
            if y == 4 and 4 <= x <= 11:
                pixels.append(rim)
            elif y in (5, 6) and 4 <= x <= 11:
                if x in (4, 11):
                    pixels.append(rim)
                else:
                    pixels.append(liq1 if (x + y) % 2 == 0 else liq2)
            elif 7 <= y <= 12 and 4 <= x <= 11:
                if x == 4:
                    pixels.append(rim)
                elif x == 11:
                    pixels.append(shade)
                elif y == 12:
                    pixels.append(shade)
                else:
                    pixels.append(metal)
            elif y == 13 and 5 <= x <= 10:
                pixels.append(shade)
            else:
                pixels.append(t)
    write_png_rgba(path, size, size, pixels)


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    clean_dir(ASSETS_DIR)
    clean_dir(DATA_DIR)

    # 1. Clean-room procedural textures (zero bytes copied from ARR jar)
    gen_errored_item_texture(ASSETS_DIR / "xycraft_core" / "textures" / "item" / "errored.png")
    gen_errored_bucket_texture(ASSETS_DIR / "xycraft_core" / "textures" / "item" / "errored_bucket.png")
    gen_checker_texture(
        ASSETS_DIR / "xycraft_core" / "textures" / "block" / "errored_still.png",
        (196, 40, 196, 220),
        (48, 28, 56, 220),
        cell=4,
    )
    gen_checker_texture(
        ASSETS_DIR / "xycraft_core" / "textures" / "block" / "errored_flowing.png",
        (216, 68, 216, 210),
        (60, 34, 70, 210),
        cell=2,
    )

    # 2. Clean-room Horizon 26.4.1 item definitions & models
    for item_id in ("errored", "errored_bucket"):
        write_json(
            ASSETS_DIR / "xycraft_core" / "items" / f"{item_id}.json",
            {"model": {"type": "minecraft:model", "model": f"xycraft_core:item/{item_id}"}},
        )
        write_json(
            ASSETS_DIR / "xycraft_core" / "models" / "item" / f"{item_id}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"xycraft_core:item/{item_id}"},
            },
        )

    # 3. Clean-room minimal en_us localization (no upstream lang file copied)
    write_json(ASSETS_DIR / "xycraft_core" / "lang" / "en_us.json", LANG_EN_US)

    # 3b. Clean-room blocks atlas: lists the errored fluid sprites explicitly. The upstream
    # atlas (xycraft_core:fxsprite procedural CloudFX sources) is intentionally NOT layered from
    # the jar; no clean-room model uses `xycraft_core:block/cloudfx*`.
    write_json(
        ASSETS_DIR / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": "xycraft_core:block/errored_still"},
                {"type": "minecraft:single", "resource": "xycraft_core:block/errored_flowing"},
            ]
        },
    )

    # 4. Clean-room Horizon 26.4.1 registry declarations
    write_json(
        DATA_DIR / "xycraft_core" / "horizon" / "item" / "errored.json",
        {
            "template": "minecraft:paper",
            "rarity": "epic",
        },
    )
    write_json(
        DATA_DIR / "xycraft_core" / "horizon" / "fluid" / "errored.json",
        {
            "sprite": "xycraft_core:block/errored_still",
            "tint": 0xFFFFFFFF,
            "world": {
                "tick_delay": 5,
                "drop_off": 1,
                "slope_find_distance": 4,
                "source_conversion": False,
                "bucket": True,
            },
        },
    )

    # 5. Clean-room standard tags matching xycraft_core's logical tags
    write_json(
        DATA_DIR / "c" / "tags" / "block" / "mushroom_blocks.json",
        {
            "values": [
                "minecraft:brown_mushroom_block",
                "minecraft:red_mushroom_block",
                "minecraft:mushroom_stem",
            ]
        },
    )
    write_json(
        DATA_DIR / "c" / "tags" / "fluid" / "hidden_from_recipe_viewers.json",
        {
            "values": [
                "xycraft_core:errored",
                "xycraft_core:flowing_errored",
            ]
        },
    )
    write_json(
        DATA_DIR / "c" / "tags" / "item" / "consumables" / "prevents_player_death.json",
        {
            "values": [
                "minecraft:totem_of_undying",
            ]
        },
    )
    write_json(
        DATA_DIR / "xycraft" / "tags" / "block" / "connected_textures" / "ignored_occlusion.json",
        {
            "values": [
                "minecraft:snow",
            ]
        },
    )
    write_json(
        DATA_DIR / "xycraft" / "tags" / "item" / "tools" / "actuator.json",
        {
            "values": [
                "minecraft:stick",
                {"id": "#c:tools/wrench", "required": False},
            ]
        },
    )

    print(f"[ARR clean-room] Generated 4 procedural textures, 2 items, 1 fluid, 5 tags, {len(LANG_EN_US)} lang keys, 1 atlas.")


if __name__ == "__main__":
    main()
