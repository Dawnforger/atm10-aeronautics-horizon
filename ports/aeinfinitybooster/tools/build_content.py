#!/usr/bin/env python3
"""Generate clean-room mod/assets and mod/data for AEInfinityBooster.

Asset policy: ARR_USE_JAR
IMPORTANT: This script NEVER reads, extracts, or copies any asset, model,
texture, sound, lang, or data file from the upstream Java jar. All textures
are procedurally generated clean-room 16x16 RGBA PNGs and all JSON files are
authored clean-room for Horizon 26.4.1.

The upstream `infinity_card` shaped recipe references `ae2:wireless_booster`,
which is absent until Applied Energistics 2 (`ae2`) is ported and installed,
so only the self-contained `dimension_card` recipe + unlock advancement are
emitted here.
"""
from __future__ import annotations

import shutil
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "aeinfinitybooster"


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def write_rgba_png(path: Path, pixels: list[list[tuple[int, int, int, int]]]) -> None:
    """Write a 16x16 RGBA PNG using pure Python stdlib."""
    height = len(pixels)
    width = len(pixels[0])
    raw = bytearray()
    for row in pixels:
        raw.append(0)  # filter type 0 (None)
        for r, g, b, a in row:
            raw.extend((r, g, b, a))
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + _png_chunk(b"IHDR", ihdr)
        + _png_chunk(b"IDAT", zlib.compress(bytes(raw), level=9))
        + _png_chunk(b"IEND", b"")
    )
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def _blank_card(
    border: tuple[int, int, int, int],
    body: tuple[int, int, int, int],
    body_hi: tuple[int, int, int, int],
    pin: tuple[int, int, int, int],
) -> list[list[tuple[int, int, int, int]]]:
    t = (0, 0, 0, 0)
    grid = [[t for _ in range(16)] for _ in range(16)]
    for y in range(2, 14):
        for x in range(3, 13):
            is_edge = x in (3, 12) or y in (2, 13)
            if is_edge:
                grid[y][x] = border
            elif (x == 4 and y < 12) or (y == 3 and x < 11):
                grid[y][x] = body_hi
            else:
                grid[y][x] = body
    # Gold contact pins along bottom edge
    for x in (4, 6, 8, 10):
        grid[13][x] = pin
        grid[14][x] = pin
    # Chamfered top-right notch
    grid[2][12] = t
    grid[3][11] = border
    return grid


def generate_infinity_card_texture(path: Path) -> None:
    """Clean-room procedural 16x16 icon: dark slate card with cyan infinity loop."""
    grid = _blank_card(
        border=(58, 70, 92, 255),
        body=(28, 36, 52, 255),
        body_hi=(46, 58, 82, 255),
        pin=(228, 184, 72, 255),
    )
    cyan = (64, 224, 240, 255)
    cyan_dim = (26, 138, 168, 255)
    white = (220, 252, 255, 255)
    # Stylized figure-8 / infinity emblem
    loop = [
        (5, 6), (6, 6), (9, 6), (10, 6),
        (5, 7), (7, 7), (8, 7), (10, 7),
        (5, 8), (6, 8), (9, 8), (10, 8),
    ]
    for x, y in loop:
        grid[y][x] = cyan
    for x, y in ((7, 6), (8, 6), (7, 8), (8, 8)):
        grid[y][x] = cyan_dim
    grid[7][7] = white
    grid[7][8] = white
    # Lower trace bars
    for x in (5, 7, 9, 10):
        grid[11][x] = cyan_dim
    write_rgba_png(path, grid)


def generate_dimension_card_texture(path: Path) -> None:
    """Clean-room procedural 16x16 icon: obsidian indigo card with ender-magenta diamond."""
    grid = _blank_card(
        border=(120, 76, 168, 255),
        body=(26, 18, 44, 255),
        body_hi=(52, 34, 82, 255),
        pin=(244, 206, 92, 255),
    )
    mag = (212, 92, 255, 255)
    violet = (128, 48, 212, 255)
    core = (112, 248, 224, 255)
    # Dimensional diamond portal emblem
    diamond_outer = [
        (7, 5), (8, 5),
        (6, 6), (9, 6),
        (5, 7), (10, 7),
        (5, 8), (10, 8),
        (6, 9), (9, 9),
        (7, 10), (8, 10),
    ]
    for x, y in diamond_outer:
        grid[y][x] = mag
    for x, y in ((7, 6), (8, 6), (6, 7), (9, 7), (6, 8), (9, 8), (7, 9), (8, 9)):
        grid[y][x] = violet
    for x, y in ((7, 7), (8, 7), (7, 8), (8, 8)):
        grid[y][x] = core
    write_rgba_png(path, grid)


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    assets_ns = MOD_DIR / "assets" / NS
    data_ns = MOD_DIR / "data" / NS
    clean_dir(MOD_DIR / "assets")
    clean_dir(MOD_DIR / "data")

    # Clean-room procedural textures
    generate_infinity_card_texture(assets_ns / "textures" / "item" / "infinity_card.png")
    generate_dimension_card_texture(assets_ns / "textures" / "item" / "dimension_card.png")

    # Item models + Horizon 26.4.1 item definitions
    for item in ("infinity_card", "dimension_card"):
        cc.write_json(
            assets_ns / "models" / "item" / f"{item}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{item}"},
            },
        )
        cc.write_item_definition(MOD_DIR, NS, item)

    # Clean-room English lang entries
    cc.write_json(
        assets_ns / "lang" / "en_us.json",
        {
            f"itemGroup.{NS}.aebooster": "AE Infinity Booster",
            f"item.{NS}.infinity_card": "Infinity Range Booster",
            f"item.{NS}.dimension_card": "Dimension Card",
            f"item.{NS}.dimension_card.tooltip": "Does not provide chunk loading capabilities.",
        },
    )

    # Horizon creative mode tab
    cc.write_json(
        data_ns / "horizon" / "creative_tab" / "aebooster.json",
        {
            "title": "AE Infinity Booster",
            "icon": f"{NS}:infinity_card",
            "items": [
                f"{NS}:infinity_card",
                f"{NS}:dimension_card",
            ],
        },
    )

    # Self-contained shaped crafting recipe for Dimension Card
    # (Upstream infinity_card recipe requires ae2:wireless_booster and is omitted until ae2 is present.)
    cc.write_json(
        data_ns / "recipe" / "dimension_card.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "E": "minecraft:ender_eye",
                "N": "minecraft:nether_star",
                "R": f"{NS}:infinity_card",
            },
            "pattern": ["RNR", "NEN", "RNR"],
            "result": {"count": 1, "id": f"{NS}:dimension_card"},
        },
    )

    # Recipe unlock advancement for Dimension Card
    cc.write_json(
        data_ns / "advancement" / "recipes" / "misc" / "dimension_card.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_item": {
                    "conditions": {"items": [{"items": f"{NS}:infinity_card"}]},
                    "trigger": "minecraft:inventory_changed",
                },
                "has_the_recipe": {
                    "conditions": {"recipe": f"{NS}:dimension_card"},
                    "trigger": "minecraft:recipe_unlocked",
                },
            },
            "requirements": [["has_the_recipe", "has_item"]],
            "rewards": {"recipes": [f"{NS}:dimension_card"]},
        },
    )

    print(
        "[ARR clean-room] generated 2 procedural textures, 2 item models, "
        "2 item definitions, en_us.json, creative_tab/aebooster.json, "
        "recipe/dimension_card.json, advancement/dimension_card.json "
        "(zero upstream jar bytes copied)"
    )


if __name__ == "__main__":
    main()
