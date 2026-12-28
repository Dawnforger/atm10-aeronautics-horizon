#!/usr/bin/env python3
"""Generate clean-room mod/data and procedural mod/assets for Cobblegen Galore.

Asset policy: ARR_USE_JAR
  - NEVER extracts or copies any texture, model, sound, or lang file from the source jar.
  - All textures are 100% clean-room procedurally drawn 16x16 RGBA PNGs.
  - All blockstates, models, item definitions, and lang strings are clean-room generated.
  - All data files are generated in Horizon 26.4.1 format (flat-string recipe keys,
    26.4.1 `condition`/`modifier` loot table shape, no `neoforge:conditions`).
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "cobblegengalore"

# 7 generator tiers: (short_name, display_name, modifier, template, hardness, resistance, sounds, ingredient, palette)
# palette = (outer_dark, outer_mid, outer_light, trim_accent, inner_glass)
TIERS = [
    (
        "block_gen_stone",
        "Stone Block Generator",
        1,
        "minecraft:copper_block",
        3.0,
        6.0,
        "minecraft:stone",
        "minecraft:smooth_stone",
        ((78, 82, 86), (126, 130, 134), (168, 172, 176), (98, 102, 108), (195, 224, 232)),
    ),
    (
        "block_gen_copper",
        "Copper Block Generator",
        2,
        "minecraft:copper_block",
        3.0,
        6.0,
        "minecraft:copper_block",
        "minecraft:copper_ingot",
        ((126, 62, 42), (192, 107, 79), (230, 152, 118), (94, 152, 130), (195, 224, 232)),
    ),
    (
        "block_gen_iron",
        "Iron Block Generator",
        4,
        "minecraft:iron_block",
        5.0,
        6.0,
        "minecraft:iron_block",
        "minecraft:iron_ingot",
        ((122, 126, 130), (188, 192, 196), (232, 236, 240), (150, 156, 162), (198, 228, 236)),
    ),
    (
        "block_gen_gold",
        "Gold Block Generator",
        8,
        "minecraft:gold_block",
        3.0,
        6.0,
        "minecraft:iron_block",
        "minecraft:gold_ingot",
        ((158, 108, 16), (236, 186, 46), (255, 234, 122), (196, 138, 22), (206, 232, 240)),
    ),
    (
        "block_gen_emerald",
        "Emerald Block Generator",
        16,
        "minecraft:emerald_block",
        5.0,
        6.0,
        "minecraft:iron_block",
        "minecraft:emerald_block",
        ((14, 102, 46), (28, 184, 88), (112, 242, 154), (20, 142, 66), (202, 238, 226)),
    ),
    (
        "block_gen_diamond",
        "Diamond Block Generator",
        32,
        "minecraft:diamond_block",
        5.0,
        6.0,
        "minecraft:iron_block",
        "minecraft:diamond_block",
        ((26, 118, 126), (78, 212, 218), (168, 250, 248), (44, 166, 174), (210, 244, 248)),
    ),
    (
        "block_gen_netherite",
        "Netherite Block Generator",
        64,
        "minecraft:netherite_block",
        50.0,
        1200.0,
        "minecraft:netherite_block",
        "minecraft:netherite_ingot",
        ((42, 34, 38), (74, 62, 66), (118, 104, 108), (168, 92, 46), (204, 216, 224)),
    ),
]

# 14 vanilla blockgen recipes (all 9 cross-mod recipes remain active in Rust rules.rs when those mods load)
VANILLA_BLOCKGEN_RECIPES = [
    ("cobblestone", "minecraft:cobblestone", 2, "minecraft:water", "minecraft:lava", None, False, False),
    ("stone", "minecraft:stone", 1, "minecraft:water", "minecraft:lava", "minecraft:stone", True, False),
    ("obsidian", "minecraft:obsidian", 1, "minecraft:water", "minecraft:lava", "minecraft:obsidian", False, True),
    ("andesite", "minecraft:andesite", 2, "minecraft:water", "minecraft:lava", "minecraft:andesite", False, False),
    ("diorite", "minecraft:diorite", 2, "minecraft:water", "minecraft:lava", "minecraft:diorite", False, False),
    ("granite", "minecraft:granite", 2, "minecraft:water", "minecraft:lava", "minecraft:granite", False, False),
    ("tuff", "minecraft:tuff", 2, "minecraft:water", "minecraft:lava", "minecraft:tuff", False, False),
    ("calcite", "minecraft:calcite", 1, "minecraft:water", "minecraft:lava", "minecraft:calcite", False, False),
    ("end_stone", "minecraft:end_stone", 1, "minecraft:water", "minecraft:lava", "minecraft:end_stone", False, False),
    ("basalt", "minecraft:basalt", 1, "minecraft:blue_ice", "minecraft:lava", None, False, False),
    ("cobbled_deepslate", "minecraft:cobbled_deepslate", 1, "minecraft:packed_ice", "minecraft:lava", None, False, False),
    ("blackstone", "minecraft:blackstone", 1, "minecraft:lava", "minecraft:lava", "minecraft:blackstone", False, False),
    ("netherrack", "minecraft:netherrack", 2, "minecraft:lava", "minecraft:lava", "minecraft:netherrack", False, False),
    ("mud", "minecraft:mud", 1, "minecraft:water", "minecraft:dirt", None, False, False),
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write a clean-room RGBA PNG with zero external dependencies."""
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def rgba(rgb: tuple[int, int, int], a: int = 255) -> tuple[int, int, int, int]:
    return (rgb[0], rgb[1], rgb[2], a)


def mix(c1: tuple[int, int, int], c2: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return (
        int(c1[0] + (c2[0] - c1[0]) * t),
        int(c1[1] + (c2[1] - c1[1]) * t),
        int(c1[2] + (c2[2] - c1[2]) * t),
    )


def make_side_texture(palette) -> list[tuple[int, int, int, int]]:
    dark, mid, light, accent, glass = palette
    water = (56, 126, 224)
    lava = (232, 108, 28)
    lava_hi = (252, 200, 74)
    px = []
    for y in range(16):
        for x in range(16):
            border = x in (0, 15) or y in (0, 15)
            frame = x in (1, 14) or y in (1, 14)
            rivet = (x in (2, 13) and y in (2, 13))
            if border:
                px.append(rgba(light if (x == 0 or y == 0) else dark))
            elif rivet:
                px.append(rgba(accent))
            elif frame:
                px.append(rgba(mid if (x + y) % 2 == 0 else mix(mid, light, 0.25)))
            elif x in (2, 13) or y in (2, 13):
                px.append(rgba(dark if (x == 13 or y == 13) else mid))
            else:
                # Inner chamber window: water on left, lava on right, stone spark center
                if x < 6:
                    c = water if (x + y) % 3 != 0 else mix(water, (130, 195, 255), 0.35)
                    px.append(rgba(c))
                elif x > 9:
                    c = lava if (x + y) % 3 != 0 else lava_hi
                    px.append(rgba(c))
                else:
                    # Subtle diagonal glass reflection & center generated pebble
                    if 6 <= x <= 9 and 6 <= y <= 9:
                        core = (142, 146, 150) if (x + y) % 2 == 0 else (106, 110, 114)
                        px.append(rgba(core))
                    elif (x == 6 and y in (4, 5)) or (x == 7 and y == 3):
                        px.append(rgba(glass))
                    else:
                        px.append(rgba(mix((34, 38, 44), glass, 0.25)))
    return px


def make_top_texture(palette) -> list[tuple[int, int, int, int]]:
    dark, mid, light, accent, _ = palette
    px = []
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px.append(rgba(light if (x == 0 or y == 0) else dark))
            elif x in (1, 14) or y in (1, 14):
                px.append(rgba(mid))
            elif x in (2, 13) or y in (2, 13):
                px.append(rgba(accent if (x == y or x + y == 15) else dark))
            elif x in (3, 12) or y in (3, 12):
                px.append(rgba(mid))
            else:
                # Output chute opening in the center with bevelled inner rim
                dist = max(abs(x - 7.5), abs(y - 7.5))
                if dist < 2.6:
                    px.append(rgba((26, 28, 32)))
                elif dist < 3.6:
                    px.append(rgba(dark))
                else:
                    px.append(rgba(mix(mid, light, 0.2 if (x + y) % 2 == 0 else 0.0)))
    return px


def make_bottom_texture(palette) -> list[tuple[int, int, int, int]]:
    dark, mid, light, accent, _ = palette
    px = []
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px.append(rgba(dark))
            elif x in (1, 14) or y in (1, 14):
                px.append(rgba(mid if (x + y) % 2 == 0 else dark))
            elif (x in (3, 12) and y in (3, 12)) or (x in (7, 8) and y in (7, 8)):
                px.append(rgba(accent))
            elif x in (4, 11) or y in (4, 11):
                px.append(rgba(dark))
            else:
                t = 0.2 if (x == 2 or y == 2) else 0.0
                px.append(rgba(mix(mid, light, t)))
    return px


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)


def main() -> None:
    # Clean generated directories to ensure zero stale artifacts
    clean_dir(MOD_DIR / "assets" / NS)
    clean_dir(MOD_DIR / "data" / NS)
    clean_dir(MOD_DIR / "data" / "minecraft")

    lang: dict[str, str] = {
        f"itemGroup.{NS}.{NS}": "Cobblegen Galore",
        f"tooltip.{NS}.rate": "Generates %sx per cycle",
    }
    tier_ids = []

    for name, display_name, modifier, template, hardness, resistance, sounds, ingredient, palette in TIERS:
        full_id = f"{NS}:{name}"
        tier_ids.append(full_id)
        short = name.removeprefix("block_gen_")

        # 1. Clean-room procedural textures (zero bytes from upstream jar)
        tex_dir = MOD_DIR / "assets" / NS / "textures" / "block"
        write_png_rgba(tex_dir / f"{short}_side.png", 16, 16, make_side_texture(palette))
        write_png_rgba(tex_dir / f"{short}_top.png", 16, 16, make_top_texture(palette))
        write_png_rgba(tex_dir / f"{short}_bottom.png", 16, 16, make_bottom_texture(palette))

        # 2. Clean-room blockstate, block model, item model, and Horizon 26.4.1 item definition
        write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{name}.json",
            {"variants": {"": {"model": f"{NS}:block/{name}"}}},
        )
        write_json(
            MOD_DIR / "assets" / NS / "models" / "block" / f"{name}.json",
            {
                "parent": "minecraft:block/cube_bottom_top",
                "textures": {
                    "bottom": f"{NS}:block/{short}_bottom",
                    "top": f"{NS}:block/{short}_top",
                    "side": f"{NS}:block/{short}_side",
                },
            },
        )
        write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{name}.json",
            {"parent": f"{NS}:block/{name}"},
        )
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}},
        )

        # 3. Clean-room lang keys
        lang[f"block.{NS}.{name}"] = display_name
        lang[f"item.{NS}.{name}"] = display_name

        # 4. Horizon 26.4.1 block declaration
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json",
            {
                "template": template,
                "item": True,
                "properties": {
                    "hardness": hardness,
                    "explosion_resistance": resistance,
                    "sounds": sounds,
                    "requires_tool": True,
                    "occludes": False,
                },
            },
        )

        # 5. Horizon 26.4.1 loot table (`condition`/`modifier` shape)
        write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{name}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": full_id,
                                "modifier": [
                                    {
                                        "type": "minecraft:copy_components",
                                        "source": "block_entity",
                                        "include": ["minecraft:custom_name"],
                                    }
                                ],
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{name}",
            },
        )

        # 6. Horizon 26.4.1 shaped crafting recipe (flat string keys, minecraft:* items)
        write_json(
            MOD_DIR / "data" / NS / "recipe" / "crafting" / f"{name}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "key": {
                    "G": "minecraft:glass",
                    "R": ingredient,
                },
                "pattern": [
                    "RRR",
                    "G G",
                    "RRR",
                ],
                "result": {
                    "id": full_id,
                    "count": 1,
                },
            },
        )

    # 7. Clean-room language file
    write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", lang)

    # 8. Creative tab
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": f"itemGroup.{NS}.{NS}",
            "icon": f"{NS}:block_gen_stone",
            "items": tier_ids,
        },
    )

    # 9. Vanilla blockgen recipes (cross-mod recipes live in Rust rules.rs and activate when those mods load)
    for rid, result, speed, left, right, modifier, c_left, c_right in VANILLA_BLOCKGEN_RECIPES:
        recipe: dict[str, object] = {
            "type": f"{NS}:blockgen",
            "result": {"id": result, "count": 1},
            "left": {"Name": left},
            "right": {"Name": right},
        }
        if modifier is not None:
            recipe["modifier"] = {"Name": modifier}
        if speed != 1:
            recipe["speed"] = speed
        if c_left:
            recipe["consumeLeft"] = True
        if c_right:
            recipe["consumeRight"] = True
        write_json(MOD_DIR / "data" / NS / "recipe" / "blockgen" / f"{rid}.json", recipe)

    # 10. Item & block tags
    write_json(MOD_DIR / "data" / NS / "tags" / "item" / "block_generators.json", {"values": tier_ids})
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"values": tier_ids},
    )

    print(
        f"[ARR clean-room] Generated {len(TIERS)} tiers, {len(TIERS) * 3} procedural PNGs, "
        f"{len(TIERS)} crafting recipes, {len(VANILLA_BLOCKGEN_RECIPES)} vanilla blockgen recipes, "
        f"0 bytes copied from upstream assets."
    )


if __name__ == "__main__":
    main()
