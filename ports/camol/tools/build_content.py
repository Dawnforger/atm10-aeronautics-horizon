#!/usr/bin/env python3
"""Generate 100% clean-room mod/assets and mod/data for Camol (`camol`).

Asset policy: ARR_USE_JAR
- Upstream JAR assets (textures, models, sounds, lang) are NEVER extracted or copied.
- All textures are procedurally generated pixel art (clean-room).
- All models, blockstates, lang strings, Horizon declarations, tags, recipes,
  loot tables, and recipe advancements are written fresh in Horizon 26.4.1 format.
"""
from __future__ import annotations

import json
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "camol"
ASSET_POLICY = "ARR_USE_JAR"


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write an RGBA PNG using only Python stdlib (clean-room generator)."""
    assert len(pixels) == width * height

    def chunk(tag: bytes, payload: bytes) -> bytes:
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF)

    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type 0 (None)
        for x in range(width):
            r, g, b, a = pixels[y * width + x]
            raw.extend((r, g, b, a))

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def make_camo_swatch(solid: bool) -> list[tuple[int, int, int, int]]:
    """Procedural 16x16 camouflage swatch icon (woodland/prism palette)."""
    # 0 = transparent, 1 = dark border, 2 = forest green, 3 = moss, 4 = sand, 5 = slate, 6 = highlight/metal
    if solid:
        palette = {
            0: (0, 0, 0, 0),
            1: (46, 52, 60, 255),
            2: (72, 112, 82, 255),
            3: (116, 148, 102, 255),
            4: (168, 152, 118, 255),
            5: (96, 108, 122, 255),
            6: (198, 208, 216, 255),
        }
    else:
        palette = {
            0: (0, 0, 0, 0),
            1: (40, 56, 40, 255),
            2: (62, 118, 66, 255),
            3: (122, 168, 92, 255),
            4: (192, 174, 118, 255),
            5: (82, 122, 146, 255),
            6: (224, 232, 214, 255),
        }

    pattern = [
        "0000000000000000",
        "0001111111111000",
        "0016622233446100",
        "0162223334455100",
        "0122233444555100",
        "0123334445522100",
        "0133444455222100",
        "0134445552233100",
        "0144555522334100",
        "0155522223344100",
        "0155222333445100",
        "0122233344455100",
        "0123334445566100",
        "0016644555661000",
        "0001111111111000",
        "0000000000000000",
    ]
    pixels: list[tuple[int, int, int, int]] = []
    for y, row in enumerate(pattern):
        for x, ch in enumerate(row):
            c = int(ch)
            # Solid camo gets a crisp reinforced metallic inner edge
            if solid and c == 1 and ((x in (2, 13) and 2 <= y <= 13) or (y in (2, 13) and 2 <= x <= 13)):
                c = 6
            pixels.append(palette[c])
    return pixels


def make_tuned_overlay() -> list[tuple[int, int, int, int]]:
    """Procedural 16x16 corner-bracket tuned swatch overlay."""
    pixels: list[tuple[int, int, int, int]] = []
    gold = (240, 200, 72, 255)
    dark = (92, 68, 22, 255)
    clear = (0, 0, 0, 0)
    for y in range(16):
        for x in range(16):
            # Clean corner L-brackets
            corner = (
                (x in (1, 2, 3) and y == 1)
                or (y in (1, 2, 3) and x == 1)
                or (x in (12, 13, 14) and y == 1)
                or (y in (1, 2, 3) and x == 14)
                or (x in (1, 2, 3) and y == 14)
                or (y in (12, 13, 14) and x == 1)
                or (x in (12, 13, 14) and y == 14)
                or (y in (12, 13, 14) and x == 14)
            )
            accent = (x, y) in ((2, 2), (13, 2), (2, 13), (13, 13))
            if corner:
                pixels.append(gold)
            elif accent:
                pixels.append(dark)
            else:
                pixels.append(clear)
    return pixels


def make_configurator_block_texture() -> list[tuple[int, int, int, int]]:
    """Procedural 16x16 copper-framed camouflage configurator block face."""
    copper_dark = (128, 72, 52, 255)
    copper_mid = (182, 108, 78, 255)
    copper_hi = (218, 146, 112, 255)
    teal = (76, 148, 132, 255)
    leaf = (88, 142, 78, 255)
    moss = (132, 172, 98, 255)
    sand = (184, 166, 116, 255)
    slate = (64, 74, 82, 255)

    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            border = x in (0, 15) or y in (0, 15)
            inner_frame = x in (1, 14) or y in (1, 14)
            rivet = (x in (2, 13) and y in (2, 13))
            if border:
                pixels.append(copper_dark)
            elif inner_frame:
                pixels.append(copper_hi if (x + y) < 16 else copper_mid)
            elif rivet:
                pixels.append(teal)
            elif x in (7, 8) or y in (7, 8):
                pixels.append(slate)
            else:
                # Subtle 4-quadrant swatch motif
                idx = ((x // 2) * 3 + (y // 2) * 5) % 4
                pixels.append((leaf, moss, sand, teal)[idx])
    return pixels


def build_assets() -> None:
    tex_item = MOD_DIR / "assets" / NS / "textures" / "item"
    tex_block = MOD_DIR / "assets" / NS / "textures" / "block"
    write_png_rgba(tex_item / "camo_item.png", 16, 16, make_camo_swatch(solid=False))
    write_png_rgba(tex_item / "solid_camo_item.png", 16, 16, make_camo_swatch(solid=True))
    write_png_rgba(tex_item / "camo_item_tuned.png", 16, 16, make_tuned_overlay())
    write_png_rgba(tex_block / "camo_configurator.png", 16, 16, make_configurator_block_texture())

    # Horizon 26.4.1 item model definitions (tuned component selects corner-bracket overlay model)
    write_json(
        MOD_DIR / "assets" / NS / "items" / "camo_item.json",
        {
            "model": {
                "type": "minecraft:condition",
                "property": "minecraft:has_component",
                "component": f"{NS}:block",
                "on_true": {"type": "minecraft:model", "model": f"{NS}:item/camo_item_tuned"},
                "on_false": {"type": "minecraft:model", "model": f"{NS}:item/camo_item"},
            }
        },
    )
    write_json(
        MOD_DIR / "assets" / NS / "items" / "solid_camo_item.json",
        {
            "model": {
                "type": "minecraft:condition",
                "property": "minecraft:has_component",
                "component": f"{NS}:block",
                "on_true": {"type": "minecraft:model", "model": f"{NS}:item/solid_camo_item_tuned"},
                "on_false": {"type": "minecraft:model", "model": f"{NS}:item/solid_camo_item"},
            }
        },
    )
    write_json(
        MOD_DIR / "assets" / NS / "items" / "camo_configurator.json",
        {"model": {"type": "minecraft:model", "model": f"{NS}:item/camo_configurator"}},
    )

    # Item models
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "camo_item.json",
        {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/camo_item"}},
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "solid_camo_item.json",
        {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/solid_camo_item"}},
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "camo_item_tuned.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": f"{NS}:item/camo_item",
                "layer1": f"{NS}:item/camo_item_tuned",
            },
        },
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "solid_camo_item_tuned.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": f"{NS}:item/solid_camo_item",
                "layer1": f"{NS}:item/camo_item_tuned",
            },
        },
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "camo_configurator.json",
        {"parent": f"{NS}:block/camo_configurator"},
    )

    # Blockstate & block model
    write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "camo_configurator.json",
        {"variants": {"": {"model": f"{NS}:block/camo_configurator"}}},
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "camo_configurator.json",
        {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/camo_configurator"}},
    )

    # Clean-room English language strings (written fresh; no upstream lang copied)
    write_json(
        MOD_DIR / "assets" / NS / "lang" / "en_us.json",
        {
            "item.camol.camo_item": "Camo",
            "item.camol.camo_item.tuned": "Camo (%s)",
            "item.camol.camo_item.tooltip": "Use on a block to disguise it (keeps original collision).",
            "item.camol.camo_item.tooltip_empty": "Combine with a block in a crafting grid to tune.",
            "item.camol.solid_camo_item": "Solid Camo",
            "item.camol.solid_camo_item.tuned": "Solid Camo (%s)",
            "item.camol.solid_camo_item.tooltip": "Use on a block to disguise it (solid mode).",
            "item.camol.solid_camo_item.tooltip_empty": "Combine with a block in a crafting grid to tune.",
            "block.camol.camo_configurator": "Camo Configurator",
        },
    )


def build_data() -> None:
    data = MOD_DIR / "data" / NS

    # Horizon item & block declarations
    write_json(data / "horizon" / "item" / "camo_item.json", {"template": "minecraft:paper"})
    write_json(data / "horizon" / "item" / "solid_camo_item.json", {"template": "minecraft:paper"})
    write_json(
        data / "horizon" / "block" / "camo_configurator.json",
        {
            "template": "minecraft:copper_block",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:copper_block",
                "requires_tool": True,
                "occludes": False,
            },
        },
    )

    # Tags (matches Camol's exact tag IDs & defaults)
    write_json(data / "tags" / "block" / "disallowed_camoable_blocks.json", {"values": []})
    write_json(
        data / "tags" / "item" / "disallowed_camo_blocks.json",
        {"values": ["#minecraft:doors", "#minecraft:beds"]},
    )

    # Recipes in Horizon 26.4.1 format (flat string keys, no shared compat tags)
    write_json(
        data / "recipe" / "camo_item.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [
                "R G",
                " B ",
                "W K",
            ],
            "key": {
                "R": "minecraft:red_dye",
                "G": "minecraft:green_dye",
                "B": "minecraft:blue_dye",
                "W": "minecraft:black_dye",
                "K": "minecraft:white_dye",
            },
            "result": {
                "id": "camol:camo_item",
                "count": 4,
            },
        },
    )
    write_json(
        data / "recipe" / "simple_camo_item.json",
        {
            "type": "camol:simple_camo_crafting",
            "camo_item": {"id": "camol:camo_item"},
        },
    )
    write_json(
        data / "recipe" / "solid_camo_item.json",
        {
            "type": "camol:simple_camo_crafting",
            "camo_item": {"id": "camol:solid_camo_item"},
        },
    )
    write_json(
        data / "recipe" / "convert_normal_camo_item.json",
        {
            "type": "camol:convert_camo_crafting",
            "camo_input": {"id": "camol:camo_item"},
            "camo_output": {"id": "camol:solid_camo_item"},
        },
    )
    write_json(
        data / "recipe" / "convert_solid_camo_item.json",
        {
            "type": "camol:convert_camo_crafting",
            "camo_input": {"id": "camol:solid_camo_item"},
            "camo_output": {"id": "camol:camo_item"},
        },
    )

    # Loot table for camo_configurator (MC 26.4.1 schema)
    write_json(
        data / "loot_table" / "blocks" / "camo_configurator.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": "camol:camo_configurator"}],
                }
            ],
        },
    )

    # Recipe unlock advancements (MC 26.4.1 schema: recipes plural array)
    write_json(
        data / "advancement" / "recipes" / "misc" / "camo_item.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_dye": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "minecraft:blue_dye"}]},
                },
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {"recipes": ["camol:camo_item"]},
                },
            },
            "requirements": [["has_the_recipe", "has_dye"]],
            "rewards": {"recipes": ["camol:camo_item"]},
        },
    )
    write_json(
        data / "advancement" / "recipes" / "misc" / "camo_item_from_solid.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_camo": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "camol:solid_camo_item"}]},
                },
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {"recipes": ["camol:convert_solid_camo_item"]},
                },
            },
            "requirements": [["has_the_recipe", "has_camo"]],
            "rewards": {"recipes": ["camol:convert_solid_camo_item"]},
        },
    )
    write_json(
        data / "advancement" / "recipes" / "misc" / "solid_camo_item_from_simple.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_camo": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "camol:camo_item"}]},
                },
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {"recipes": ["camol:convert_normal_camo_item"]},
                },
            },
            "requirements": [["has_the_recipe", "has_camo"]],
            "rewards": {"recipes": ["camol:convert_normal_camo_item"]},
        },
    )


def main() -> None:
    build_assets()
    build_data()
    print(f"[{ASSET_POLICY}] Generated clean-room assets & data in {MOD_DIR}")


if __name__ == "__main__":
    main()
