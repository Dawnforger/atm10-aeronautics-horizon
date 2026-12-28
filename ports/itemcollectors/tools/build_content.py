#!/usr/bin/env python3
"""Generate 100% clean-room mod/assets and mod/data for Item Collectors.

Asset policy: ARR_USE_JAR
- NEVER copies textures, models, sounds, atlases, or lang files from the upstream jar.
- Procedurally generates original 16x16 PNG textures, stepped collector block models,
  26.4.1 item definitions, blockstates, and English lang keys from scratch.
- Generates Horizon 26.4.1 block definitions, recipes, loot tables, advancements,
  and pickaxe mineable tag cleanly matching the functional specification.
"""
from __future__ import annotations

import json
import struct
import shutil
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "itemcollectors"
FACINGS = ["down", "up", "north", "south", "west", "east"]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png(path: Path, width: int, height: int, rgba_rows: list[bytes]) -> None:
    """Write a minimal RGBA PNG file using only stdlib struct + zlib."""
    path.parent.mkdir(parents=True, exist_ok=True)

    def chunk(tag: bytes, payload: bytes) -> bytes:
        return (
            struct.pack(">I", len(payload))
            + tag
            + payload
            + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF)
        )

    raw = b"".join(b"\x00" + row for row in rgba_rows)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    path.write_bytes(png)


def generate_collector_texture(path: Path, accent: tuple[int, int, int], core: tuple[int, int, int]) -> None:
    """Clean-room procedural 16x16 collector texture: dark basalt/obsidian frame + glowing core."""
    base_dark = (22, 24, 34, 255)
    base_mid = (36, 40, 56, 255)
    base_hi = (56, 62, 84, 255)
    acc = (accent[0], accent[1], accent[2], 255)
    cor = (core[0], core[1], core[2], 255)
    rows: list[bytes] = []
    for y in range(16):
        row = bytearray()
        for x in range(16):
            border = x in (0, 15) or y in (0, 15)
            inner_ring = x in (3, 12) and 3 <= y <= 12 or y in (3, 12) and 3 <= x <= 12
            center = 6 <= x <= 9 and 6 <= y <= 9
            if border:
                px = base_dark
            elif center:
                px = cor if (x in (7, 8) and y in (7, 8)) else acc
            elif inner_ring:
                px = acc
            elif (x + y) % 4 == 0:
                px = base_hi
            else:
                px = base_mid
            row.extend(px)
        rows.append(bytes(row))
    write_png(path, 16, 16, rows)


def collector_block_model(texture_id: str) -> dict:
    """Clean-room stepped pedestal + crystal core geometry."""
    tex_face = {"uv": [0, 0, 16, 16], "texture": "#all"}
    faces = {d: tex_face for d in FACINGS}
    return {
        "textures": {"particle": texture_id, "all": texture_id},
        "elements": [
            {"from": [2, 0, 2], "to": [14, 2, 14], "faces": faces},
            {"from": [4, 2, 4], "to": [12, 4, 12], "faces": faces},
            {"from": [6, 4, 6], "to": [10, 6, 10], "faces": faces},
            {"from": [5, 6, 5], "to": [11, 12, 11], "faces": faces},
        ],
    }


def collector_blockstate(model_id: str) -> dict:
    return {
        "variants": {
            "facing=down": {"model": model_id},
            "facing=up": {"model": model_id, "x": 180},
            "facing=north": {"model": model_id, "x": 90, "y": 180},
            "facing=south": {"model": model_id, "x": 90},
            "facing=west": {"model": model_id, "x": 90, "y": 90},
            "facing=east": {"model": model_id, "x": 90, "y": 270},
        }
    }


def collector_block_def() -> dict:
    """Horizon 26.4.1 block definition matching CollectorBlock properties."""
    return {
        "template": "minecraft:stone",
        "item": True,
        "state_properties": {
            "facing": {
                "type": "enum",
                "values": FACINGS,
            }
        },
        "properties": {
            "hardness": 5.0,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:stone",
            "requires_tool": True,
            "occludes": False,
        },
    }


def self_drop_loot_table(item_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1.0,
                "conditions": [{"condition": "minecraft:survives_explosion"}],
                "entries": [{"type": "minecraft:item", "name": item_id}],
            }
        ],
    }


def main() -> None:
    # Clean previously generated directories so no stale files linger.
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    # Clean-room procedural assets (zero bytes taken from upstream ARR jar).
    generate_collector_texture(
        MOD_DIR / "assets" / NS / "textures" / "block" / "basic_collector.png",
        accent=(56, 178, 172),   # teal
        core=(160, 245, 235),    # pale cyan core
    )
    generate_collector_texture(
        MOD_DIR / "assets" / NS / "textures" / "block" / "advanced_collector.png",
        accent=(212, 160, 62),   # amber gold
        core=(218, 128, 255),    # bright ender violet core
    )

    for name in ("basic_collector", "advanced_collector"):
        full_id = f"{NS}:{name}"
        block_model = f"{NS}:block/{name}"
        item_model = f"{NS}:item/{name}"
        tex_id = f"{NS}:block/{name}"

        write_json(MOD_DIR / "assets" / NS / "blockstates" / f"{name}.json", collector_blockstate(block_model))
        write_json(MOD_DIR / "assets" / NS / "models" / "block" / f"{name}.json", collector_block_model(tex_id))
        write_json(MOD_DIR / "assets" / NS / "models" / "item" / f"{name}.json", {"parent": block_model})
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": item_model}},
        )

        # Horizon 26.4.1 block definition + self-drop loot table
        write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json", collector_block_def())
        write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{name}.json", self_drop_loot_table(full_id))

    # Clean-room English language file
    write_json(
        MOD_DIR / "assets" / NS / "lang" / "en_us.json",
        {
            "block.itemcollectors.basic_collector": "Basic Item Collector",
            "block.itemcollectors.advanced_collector": "Advanced Item Collector",
            "item.itemcollectors.basic_collector": "Basic Item Collector",
            "item.itemcollectors.advanced_collector": "Advanced Item Collector",
            "itemcollectors.basic_collector.info.range": "Max collection range: %s blocks",
            "itemcollectors.advancement.basic_collector.title": "Basic Item Collector",
            "itemcollectors.advancement.basic_collector.description": "Craft a Basic Item Collector",
            "itemcollectors.advancement.advanced_collector.title": "Advanced Item Collector",
            "itemcollectors.advancement.advanced_collector.description": "Craft an Advanced Item Collector",
        },
    )

    # Recipes (26.4.1 format, zero neoforge:conditions)
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "basic_collector.json",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": [" A ", " B ", "BBB"],
            "key": {
                "A": {"tag": "c:ender_pearls"},
                "B": {"tag": "c:obsidians"},
            },
            "result": {"id": f"{NS}:basic_collector"},
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "advanced_collector.json",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": [" A ", " B ", "CCC"],
            "key": {
                "A": {"item": "minecraft:ender_eye"},
                "B": {"item": f"{NS}:basic_collector"},
                "C": {"tag": "c:obsidians"},
            },
            "result": {"id": f"{NS}:advanced_collector"},
        },
    )

    # Recipe unlock advancements
    write_json(
        MOD_DIR / "data" / NS / "advancement" / "recipes" / "misc" / "basic_collector.json",
        {
            "parent": "minecraft:recipes/root",
            "display": {
                "icon": {"id": f"{NS}:basic_collector"},
                "title": {"translate": "itemcollectors.advancement.basic_collector.title"},
                "description": {"translate": "itemcollectors.advancement.basic_collector.description"},
                "frame": "task",
                "show_toast": False,
                "announce_to_chat": False,
                "hidden": False,
            },
            "criteria": {
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {"recipe": f"{NS}:basic_collector"},
                },
                "recipe_condition": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "#c:ender_pearls"}]},
                },
            },
            "requirements": [["has_the_recipe", "recipe_condition"]],
            "rewards": {"recipes": [f"{NS}:basic_collector"]},
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "advancement" / "recipes" / "misc" / "advanced_collector.json",
        {
            "parent": "minecraft:recipes/root",
            "display": {
                "icon": {"id": f"{NS}:advanced_collector"},
                "title": {"translate": "itemcollectors.advancement.advanced_collector.title"},
                "description": {"translate": "itemcollectors.advancement.advanced_collector.description"},
                "frame": "task",
                "show_toast": False,
                "announce_to_chat": False,
                "hidden": False,
            },
            "criteria": {
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {"recipe": f"{NS}:advanced_collector"},
                },
                "recipe_condition": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": f"{NS}:basic_collector"}]},
                },
            },
            "requirements": [["has_the_recipe", "recipe_condition"]],
            "rewards": {"recipes": [f"{NS}:advanced_collector"]},
        },
    )

    # Pickaxe mineable tag
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "replace": False,
            "values": [f"{NS}:basic_collector", f"{NS}:advanced_collector"],
        },
    )

    print("[ARR_CLEANROOM] Generated clean-room assets (2 PNGs, 2 blockstates, 4 models, 2 item defs, en_us.json) and data (2 blocks, 2 recipes, 2 loot tables, 2 advancements, 1 pickaxe tag).")


if __name__ == "__main__":
    main()
