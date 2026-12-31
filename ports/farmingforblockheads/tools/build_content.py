#!/usr/bin/env python3
"""Generate clean-room mod/assets and mod/data for Farming for Blockheads.

Asset policy: ARR_USE_JAR
  - NEVER copies textures, models, sounds, or lang files from the upstream jar.
  - Emits 100% clean-room procedural 16x16 PNG textures, blockstates, models,
    item definitions, English lang keys, Horizon block/item declarations,
    vanilla-compatible crafting recipes, 26.4.1 loot tables, and tags.
  - Emits NO foreign mod namespaces (avoids cross-addon namespace collisions).
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "farmingforblockheads"

BLOCKS = [
    "market",
    "chicken_nest",
    "feeding_trough",
    "fertilized_farmland_rich",
    "fertilized_farmland_healthy",
    "fertilized_farmland_stable",
    "fertilized_farmland_rich_stable",
    "fertilized_farmland_healthy_stable",
]

FARMLAND_BLOCKS = [
    "fertilized_farmland_rich",
    "fertilized_farmland_healthy",
    "fertilized_farmland_stable",
    "fertilized_farmland_rich_stable",
    "fertilized_farmland_healthy_stable",
]

FERTILIZER_ITEMS = [
    "red_fertilizer",
    "green_fertilizer",
    "yellow_fertilizer",
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write a clean-room RGBA PNG using only Python stdlib."""
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), level=9))
        + chunk(b"IEND", b"")
    )
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def _hash2(x: int, y: int, seed: int) -> int:
    v = (x * 374761393 + y * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    v = ((v ^ (v >> 13)) * 1274126177) & 0xFFFFFFFF
    return (v ^ (v >> 16)) & 0xFF


def _clamp(v: int) -> int:
    return max(0, min(255, v))


def _tint(rgb: tuple[int, int, int], delta: int) -> tuple[int, int, int, int]:
    return (_clamp(rgb[0] + delta), _clamp(rgb[1] + delta), _clamp(rgb[2] + delta), 255)


def make_farmland_texture(
    path: Path,
    moist: bool,
    flecks: list[tuple[int, int, int]],
    seed: int,
) -> None:
    base = (82, 54, 34) if moist else (130, 92, 62)
    furrow = (62, 40, 24) if moist else (105, 72, 46)
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        is_furrow = (y % 4) == 0
        for x in range(16):
            h = _hash2(x, y, seed)
            c = furrow if is_furrow else base
            if h < 26:
                pixels.append((*flecks[h % len(flecks)], 255))
            else:
                delta = ((h % 19) - 9) * 2
                pixels.append(_tint(c, delta))
    write_png_rgba(path, 16, 16, pixels)


def make_market_top_texture(path: Path) -> None:
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            stripe = ((x // 2) % 2) == 0
            h = _hash2(x, y, 101)
            delta = (h % 9) - 4
            base = (196, 52, 48) if stripe else (240, 234, 222)
            if y in (0, 15):
                base = (122, 86, 52)
            pixels.append(_tint(base, delta))
    write_png_rgba(path, 16, 16, pixels)


def make_market_side_texture(path: Path) -> None:
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            h = _hash2(x, y, 102)
            delta = (h % 11) - 5
            if y < 3:
                stripe = ((x // 2) % 2) == 0
                base = (196, 52, 48) if stripe else (240, 234, 222)
            elif y == 3 or y == 8:
                base = (104, 70, 40)
            elif x < 2 or x > 13:
                base = (118, 82, 48)
            else:
                base = (164, 124, 78) if (y % 4) != 0 else (142, 104, 62)
            pixels.append(_tint(base, delta))
    write_png_rgba(path, 16, 16, pixels)


def make_market_bottom_texture(path: Path) -> None:
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            h = _hash2(x, y, 103)
            delta = (h % 11) - 5
            base = (138, 100, 60) if (y % 4) != 0 else (112, 78, 44)
            pixels.append(_tint(base, delta))
    write_png_rgba(path, 16, 16, pixels)


def make_chicken_nest_texture(path: Path) -> None:
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            h = _hash2(x, y, 201)
            delta = (h % 17) - 8
            dist = max(abs(x - 7.5), abs(y - 7.5))
            if dist < 4.5:
                # Warm recessed straw hollow with tiny cream egg speck
                base = (244, 238, 220) if (x in (7, 8) and y in (7, 8)) else (148, 118, 50)
            elif dist < 6.5:
                base = (212, 178, 72)
            else:
                base = (182, 146, 52)
            pixels.append(_tint(base, delta))
    write_png_rgba(path, 16, 16, pixels)


def make_feeding_trough_texture(path: Path) -> None:
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            h = _hash2(x, y, 301)
            delta = (h % 13) - 6
            border = x < 2 or x > 13 or y < 2 or y > 13
            if border:
                base = (128, 88, 52)
            else:
                base = (204, 170, 74) if h % 3 != 0 else (178, 144, 58)
            pixels.append(_tint(base, delta))
    write_png_rgba(path, 16, 16, pixels)


def make_fertilizer_bag_texture(path: Path, accent: tuple[int, int, int], seed: int) -> None:
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            # Clean-room pouch silhouette centered in 16x16
            in_tie = y in (2, 3) and 6 <= x <= 9
            in_neck = y == 4 and 5 <= x <= 10
            in_body = 5 <= y <= 13 and 3 <= x <= 12
            if not (in_tie or in_neck or in_body):
                pixels.append((0, 0, 0, 0))
                continue
            h = _hash2(x, y, seed)
            delta = (h % 11) - 5
            if in_tie:
                base = (204, 184, 140)
            elif in_neck:
                base = (146, 118, 76)
            elif y in (5, 13) or x in (3, 12):
                base = (108, 86, 56)
            elif 7 <= y <= 11 and 5 <= x <= 10:
                base = accent
            else:
                base = (198, 176, 138)
            pixels.append(_tint(base, delta))
    write_png_rgba(path, 16, 16, pixels)


def generate_assets() -> dict[str, int]:
    assets = MOD_DIR / "assets" / NS
    if assets.exists():
        shutil.rmtree(assets)

    tex_block = assets / "textures" / "block"
    tex_item = assets / "textures" / "item"

    # Clean-room procedural textures
    make_market_top_texture(tex_block / "market_top.png")
    make_market_side_texture(tex_block / "market_side.png")
    make_market_bottom_texture(tex_block / "market_bottom.png")
    make_chicken_nest_texture(tex_block / "chicken_nest.png")
    make_feeding_trough_texture(tex_block / "feeding_trough.png")

    farmland_palettes = {
        "fertilized_farmland_rich": ([(78, 198, 86), (110, 224, 96)], 401),
        "fertilized_farmland_healthy": ([(216, 72, 68), (238, 112, 92)], 402),
        "fertilized_farmland_stable": ([(238, 206, 68), (246, 228, 112)], 403),
        "fertilized_farmland_rich_stable": ([(78, 198, 86), (238, 206, 68)], 404),
        "fertilized_farmland_healthy_stable": ([(216, 72, 68), (238, 206, 68)], 405),
    }
    for name, (flecks, seed) in farmland_palettes.items():
        make_farmland_texture(tex_block / f"{name}.png", False, flecks, seed)
        make_farmland_texture(tex_block / f"{name}_moist.png", True, flecks, seed + 50)

    make_fertilizer_bag_texture(tex_item / "red_fertilizer.png", (212, 62, 58), 501)
    make_fertilizer_bag_texture(tex_item / "green_fertilizer.png", (68, 188, 76), 502)
    make_fertilizer_bag_texture(tex_item / "yellow_fertilizer.png", (236, 198, 54), 503)

    # Block models + blockstates
    write_json(
        assets / "models" / "block" / "market.json",
        {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "top": f"{NS}:block/market_top",
                "bottom": f"{NS}:block/market_bottom",
                "side": f"{NS}:block/market_side",
            },
        },
    )
    write_json(
        assets / "blockstates" / "market.json",
        {"variants": {"": {"model": f"{NS}:block/market"}}},
    )

    write_json(
        assets / "models" / "block" / "chicken_nest.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": f"{NS}:block/chicken_nest",
                "all": f"{NS}:block/chicken_nest",
            },
            "elements": [
                {
                    "from": [1, 0, 1],
                    "to": [15, 4, 15],
                    "faces": {
                        "down": {"uv": [1, 1, 15, 15], "texture": "#all", "cullface": "down"},
                        "up": {"uv": [1, 1, 15, 15], "texture": "#all"},
                        "north": {"uv": [1, 12, 15, 16], "texture": "#all"},
                        "south": {"uv": [1, 12, 15, 16], "texture": "#all"},
                        "west": {"uv": [1, 12, 15, 16], "texture": "#all"},
                        "east": {"uv": [1, 12, 15, 16], "texture": "#all"},
                    },
                }
            ],
        },
    )
    write_json(
        assets / "blockstates" / "chicken_nest.json",
        {"variants": {"": {"model": f"{NS}:block/chicken_nest"}}},
    )

    write_json(
        assets / "models" / "block" / "feeding_trough.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": f"{NS}:block/feeding_trough",
                "all": f"{NS}:block/feeding_trough",
                "wood": f"{NS}:block/market_bottom",
            },
            "elements": [
                {
                    "from": [1, 0, 1],
                    "to": [15, 8, 15],
                    "faces": {
                        "down": {"uv": [1, 1, 15, 15], "texture": "#wood", "cullface": "down"},
                        "up": {"uv": [1, 1, 15, 15], "texture": "#all"},
                        "north": {"uv": [1, 8, 15, 16], "texture": "#wood"},
                        "south": {"uv": [1, 8, 15, 16], "texture": "#wood"},
                        "west": {"uv": [1, 8, 15, 16], "texture": "#wood"},
                        "east": {"uv": [1, 8, 15, 16], "texture": "#wood"},
                    },
                }
            ],
        },
    )
    write_json(
        assets / "blockstates" / "feeding_trough.json",
        {"variants": {"": {"model": f"{NS}:block/feeding_trough"}}},
    )

    for name in FARMLAND_BLOCKS:
        write_json(
            assets / "models" / "block" / f"{name}.json",
            {
                "parent": "minecraft:block/template_cube_bottom_top_indented",
                "textures": {
                    "bottom": "minecraft:block/dirt",
                    "side": "minecraft:block/dirt",
                    "top": f"{NS}:block/{name}",
                },
            },
        )
        write_json(
            assets / "models" / "block" / f"{name}_moist.json",
            {
                "parent": "minecraft:block/template_cube_bottom_top_indented",
                "textures": {
                    "bottom": "minecraft:block/dirt",
                    "side": "minecraft:block/dirt",
                    "top": f"{NS}:block/{name}_moist",
                },
            },
        )
        variants = {}
        for m in range(7):
            variants[f"moisture={m}"] = {"model": f"{NS}:block/{name}"}
        variants["moisture=7"] = {"model": f"{NS}:block/{name}_moist"}
        write_json(assets / "blockstates" / f"{name}.json", {"variants": variants})

    # Item models + Horizon 26.4.1 item model definitions
    for b in BLOCKS:
        write_json(assets / "models" / "item" / f"{b}.json", {"parent": f"{NS}:block/{b}"})
        write_json(
            assets / "items" / f"{b}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{b}"}},
        )

    for it in FERTILIZER_ITEMS:
        write_json(
            assets / "models" / "item" / f"{it}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{it}"},
            },
        )
        write_json(
            assets / "items" / f"{it}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{it}"}},
        )

    # Clean-room English language file
    write_json(
        assets / "lang" / "en_us.json",
        {
            f"itemGroup.{NS}.{NS}": "Farming for Blockheads",
            f"block.{NS}.market": "Market",
            f"block.{NS}.chicken_nest": "Chicken Nest",
            f"block.{NS}.feeding_trough": "Feeding Trough",
            f"block.{NS}.fertilized_farmland_rich": "Rich Fertilized Farmland",
            f"block.{NS}.fertilized_farmland_healthy": "Healthy Fertilized Farmland",
            f"block.{NS}.fertilized_farmland_stable": "Stable Fertilized Farmland",
            f"block.{NS}.fertilized_farmland_rich_stable": "Rich & Stable Fertilized Farmland",
            f"block.{NS}.fertilized_farmland_healthy_stable": "Healthy & Stable Fertilized Farmland",
            f"item.{NS}.red_fertilizer": "Red Fertilizer (Healthy)",
            f"item.{NS}.green_fertilizer": "Green Fertilizer (Rich)",
            f"item.{NS}.yellow_fertilizer": "Yellow Fertilizer (Stable)",
            f"tooltip.{NS}.red_fertilizer": "Bonus crop growth chance (cannot combine with Green)",
            f"tooltip.{NS}.green_fertilizer": "Bonus crop yield chance (cannot combine with Red)",
            f"tooltip.{NS}.yellow_fertilizer": "Prevents trampling and drying back into dirt",
            f"tooltip.{NS}.chicken_nest": "Collects dropped eggs within 8 blocks",
            f"tooltip.{NS}.feeding_trough": "Automatically feeds nearby animals to breed",
            f"container.{NS}.market": "Market",
            f"entity.{NS}.merchant": "Merchant",
            f"{NS}.subtitle.falling": "Merchant arriving from above",
            f"category.{NS}.seeds": "Seeds",
            f"category.{NS}.saplings": "Saplings",
            f"category.{NS}.flowers": "Flowers",
            f"category.{NS}.other": "Other",
        },
    )

    return {"textures": 16, "blockstates": len(BLOCKS), "items": len(BLOCKS) + len(FERTILIZER_ITEMS)}


def _block_loot(block_id: str, drop_item: str) -> dict:
    """MC 26.4.1 block loot table (singular pool condition, integer rolls, no bonus_rolls)."""
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": drop_item}],
                "rolls": 1,
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id}",
    }


def _recipe_advancement(recipe_name: str, criterion_name: str, item_or_tag: str) -> dict:
    """MC 26.4.1 recipe unlock advancement (plural 'recipes' in recipe_unlocked)."""
    return {
        "parent": "minecraft:recipes/root",
        "criteria": {
            criterion_name: {
                "conditions": {"items": [{"items": item_or_tag}]},
                "trigger": "minecraft:inventory_changed",
            },
            "has_the_recipe": {
                "conditions": {"recipes": f"{NS}:{recipe_name}"},
                "trigger": "minecraft:recipe_unlocked",
            },
        },
        "requirements": [["has_the_recipe", criterion_name]],
        "rewards": {"recipes": [f"{NS}:{recipe_name}"]},
    }


def generate_data() -> dict[str, int]:
    data_root = MOD_DIR / "data"
    if data_root.exists():
        shutil.rmtree(data_root)

    ns_data = data_root / NS

    # Horizon block declarations (real block IDs for "sounds")
    write_json(
        ns_data / "horizon" / "block" / "market.json",
        {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 3.0,
                "sounds": "minecraft:oak_planks",
                "requires_tool": False,
                "occludes": False,
            },
        },
    )
    write_json(
        ns_data / "horizon" / "block" / "chicken_nest.json",
        {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 1.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:hay_block",
                "requires_tool": False,
                "occludes": False,
            },
        },
    )
    write_json(
        ns_data / "horizon" / "block" / "feeding_trough.json",
        {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 1.0,
                "explosion_resistance": 2.0,
                "sounds": "minecraft:oak_planks",
                "requires_tool": False,
                "occludes": False,
            },
        },
    )
    for name in FARMLAND_BLOCKS:
        write_json(
            ns_data / "horizon" / "block" / f"{name}.json",
            {
                "template": "minecraft:farmland",
                "base_block": "minecraft:dirt",
                "item": True,
                "properties": {
                    "hardness": 0.6,
                    "explosion_resistance": 0.6,
                    "sounds": "minecraft:farmland",
                    "requires_tool": False,
                    "occludes": False,
                },
            },
        )

    # Horizon item declarations (fertilizers)
    for it in FERTILIZER_ITEMS:
        write_json(
            ns_data / "horizon" / "item" / f"{it}.json",
            {"template": "minecraft:bone_meal"},
        )

    # Creative tab
    write_json(
        ns_data / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": f"itemGroup.{NS}.{NS}",
            "icon": f"{NS}:market",
            "items": [f"{NS}:{b}" for b in BLOCKS] + [f"{NS}:{it}" for it in FERTILIZER_ITEMS],
        },
    )

    # Exact vanilla-compatible shaped crafting recipes (using vanilla items/tags)
    recipes = {
        "market": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "C": "minecraft:red_wool",
                "P": "#minecraft:planks",
                "W": "#minecraft:logs",
            },
            "pattern": ["PCP", "W W", "WWW"],
            "result": {"count": 1, "id": f"{NS}:market"},
        },
        "chicken_nest": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "H": "minecraft:hay_block",
                "P": "#minecraft:planks",
            },
            "pattern": ["PHP"],
            "result": {"count": 1, "id": f"{NS}:chicken_nest"},
        },
        "feeding_trough": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "C": "minecraft:golden_carrot",
                "H": "minecraft:hay_block",
                "P": "#minecraft:planks",
            },
            "pattern": ["PCP", "PHP"],
            "result": {"count": 1, "id": f"{NS}:feeding_trough"},
        },
        "green_fertilizer": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "G": "minecraft:green_dye",
                "N": "minecraft:gold_nugget",
                "S": "minecraft:wheat_seeds",
                "W": "minecraft:wheat",
            },
            "pattern": ["GGG", "NSN", "WWW"],
            "result": {"count": 4, "id": f"{NS}:green_fertilizer"},
        },
        "red_fertilizer": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "B": "minecraft:bone_meal",
                "N": "minecraft:gold_nugget",
                "R": "minecraft:red_dye",
                "S": "minecraft:wheat_seeds",
            },
            "pattern": ["RRR", "NSN", "BBB"],
            "result": {"count": 4, "id": f"{NS}:red_fertilizer"},
        },
        "yellow_fertilizer": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "D": "minecraft:dirt",
                "G": "minecraft:yellow_dye",
                "N": "minecraft:gold_nugget",
                "S": "minecraft:wheat_seeds",
            },
            "pattern": ["GGG", "NSN", "DDD"],
            "result": {"count": 4, "id": f"{NS}:yellow_fertilizer"},
        },
    }
    for name, rec in recipes.items():
        write_json(ns_data / "recipe" / f"{name}.json", rec)

    # Loot tables (MC 26.4.1 format; farmland drops minecraft:dirt matching upstream)
    for b in BLOCKS:
        drop = "minecraft:dirt" if b in FARMLAND_BLOCKS else f"{NS}:{b}"
        write_json(ns_data / "loot_table" / "blocks" / f"{b}.json", _block_loot(b, drop))

    # Recipe unlock advancements (MC 26.4.1 format)
    advancements = {
        "decorations/chicken_nest": ("chicken_nest", "has_wheat", "minecraft:wheat"),
        "decorations/feeding_trough": ("feeding_trough", "has_gold_ingot", "minecraft:gold_ingot"),
        "decorations/market": ("market", "has_wool", "#minecraft:wool"),
        "misc/green_fertilizer": ("green_fertilizer", "has_wheat_seeds", "minecraft:wheat_seeds"),
        "misc/red_fertilizer": ("red_fertilizer", "has_wheat_seeds", "minecraft:wheat_seeds"),
        "misc/yellow_fertilizer": ("yellow_fertilizer", "has_wheat_seeds", "minecraft:wheat_seeds"),
    }
    for rel_path, (rec, crit, item) in advancements.items():
        write_json(
            ns_data / "advancement" / "recipes" / f"{rel_path}.json",
            _recipe_advancement(rec, crit, item),
        )

    # Block & item tags
    tag_sets = {
        "fertilized_farmland": FARMLAND_BLOCKS,
        "healthy_farmland": ["fertilized_farmland_healthy_stable", "fertilized_farmland_healthy"],
        "rich_farmland": ["fertilized_farmland_rich_stable", "fertilized_farmland_rich"],
        "stable_farmland": [
            "fertilized_farmland_healthy_stable",
            "fertilized_farmland_rich_stable",
            "fertilized_farmland_stable",
        ],
    }
    for tag_name, vals in tag_sets.items():
        payload = {"values": [f"{NS}:{v}" for v in vals]}
        write_json(ns_data / "tags" / "block" / f"{tag_name}.json", payload)
        write_json(ns_data / "tags" / "item" / f"{tag_name}.json", payload)

    # Standard minecraft & c tags (grows_crops + supports_crops required by Horizon 26.4.1!)
    farmland_ids = {"values": [f"{NS}:{v}" for v in FARMLAND_BLOCKS]}
    write_json(data_root / "minecraft" / "tags" / "block" / "dirt.json", farmland_ids)
    write_json(data_root / "minecraft" / "tags" / "block" / "grows_crops.json", farmland_ids)
    write_json(data_root / "minecraft" / "tags" / "block" / "supports_crops.json", farmland_ids)
    write_json(data_root / "minecraft" / "tags" / "block" / "supports_vegetation.json", farmland_ids)
    write_json(
        data_root / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
        {"values": [f"{NS}:market", f"{NS}:chicken_nest", f"{NS}:feeding_trough"]},
    )
    write_json(
        data_root / "minecraft" / "tags" / "block" / "mineable" / "shovel.json",
        farmland_ids,
    )
    write_json(
        data_root / "c" / "tags" / "block" / "relocation_not_supported.json",
        {"values": [f"{NS}:market"]},
    )

    return {
        "blocks": len(BLOCKS),
        "items": len(FERTILIZER_ITEMS),
        "recipes": len(recipes),
        "advancements": len(advancements),
        "loot_tables": len(BLOCKS),
    }


def main() -> None:
    assets = generate_assets()
    data = generate_data()
    print(f"[CLEAN_ROOM_ORIGINAL] assets={assets} data={data}")


if __name__ == "__main__":
    main()
