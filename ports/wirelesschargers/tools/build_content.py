#!/usr/bin/env python3
"""Generate 100% clean-room Horizon 26.4.1 data and procedural assets for Wireless Chargers.

Asset policy: CLEAN_ROOM_ORIGINAL
- NEVER reads, copies, or extracts textures, models, sounds, lang, or JSON bytes from the upstream jar.
- Procedurally synthesizes crisp 16x16 PNG textures, blockstates, models, 26.4.1 item definitions,
  en_us.json, Horizon block declarations, 26.4.1 recipes, 26.4.1 loot tables, advancements, and
  vanilla mineable tags purely from clean-room specifications.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "wirelesschargers"

CHARGERS = [
    {
        "name": "basic_wireless_block_charger",
        "display": "Basic Wireless Block Charger",
        "frame": (78, 86, 98, 255),
        "trim": (124, 134, 148, 255),
        "inner": (34, 42, 54, 255),
        "core": (56, 178, 232, 255),
        "core_bright": (160, 236, 255, 255),
        "recipe": {
            "type": "minecraft:crafting_shaped",
            "category": "redstone",
            "pattern": [" A ", "BCB", "BDB"],
            "key": {
                "A": "minecraft:glowstone_dust",
                "B": "minecraft:iron_ingot",
                "C": "minecraft:ender_pearl",
                "D": "minecraft:redstone_block",
            },
            "result": {"id": f"{NS}:basic_wireless_block_charger"},
        },
    },
    {
        "name": "advanced_wireless_block_charger",
        "display": "Advanced Wireless Block Charger",
        "frame": (52, 56, 68, 255),
        "trim": (222, 178, 68, 255),
        "inner": (26, 30, 44, 255),
        "core": (0, 214, 240, 255),
        "core_bright": (205, 255, 255, 255),
        "recipe": {
            "type": "minecraft:crafting_shaped",
            "category": "redstone",
            "pattern": [" A ", "BCB", "DED"],
            "key": {
                "A": "minecraft:glowstone_dust",
                "B": "minecraft:iron_ingot",
                "C": f"{NS}:basic_wireless_block_charger",
                "D": "minecraft:blaze_powder",
                "E": "minecraft:redstone_block",
            },
            "result": {"id": f"{NS}:advanced_wireless_block_charger"},
        },
    },
    {
        "name": "basic_wireless_player_charger",
        "display": "Basic Wireless Player Charger",
        "frame": (84, 88, 92, 255),
        "trim": (204, 168, 72, 255),
        "inner": (28, 42, 34, 255),
        "core": (48, 204, 128, 255),
        "core_bright": (176, 255, 210, 255),
        "recipe": {
            "type": "minecraft:crafting_shaped",
            "category": "redstone",
            "pattern": [" A ", "BCB", "BDB"],
            "key": {
                "A": "minecraft:gold_ingot",
                "B": "minecraft:iron_ingot",
                "C": "minecraft:ender_pearl",
                "D": "minecraft:redstone_block",
            },
            "result": {"id": f"{NS}:basic_wireless_player_charger"},
        },
    },
    {
        "name": "advanced_wireless_player_charger",
        "display": "Advanced Wireless Player Charger",
        "frame": (48, 42, 62, 255),
        "trim": (236, 192, 74, 255),
        "inner": (38, 22, 48, 255),
        "core": (214, 92, 240, 255),
        "core_bright": (255, 212, 255, 255),
        "recipe": {
            "type": "minecraft:crafting_shaped",
            "category": "redstone",
            "pattern": [" A ", "BCB", "DED"],
            "key": {
                "A": "minecraft:glowstone_dust",
                "B": "minecraft:gold_ingot",
                "C": f"{NS}:basic_wireless_player_charger",
                "D": "minecraft:blaze_powder",
                "E": "minecraft:redstone_block",
            },
            "result": {"id": f"{NS}:advanced_wireless_player_charger"},
        },
    },
]


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def write_rgba_png(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write an RGBA PNG using Python stdlib only."""
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))
    compressed = zlib.compress(bytes(raw), level=9)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", compressed) + _png_chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def make_charger_texture(spec: dict, face: str) -> list[tuple[int, int, int, int]]:
    """Procedurally generate a crisp 16x16 wireless coil/pedestal texture."""
    w, h = 16, 16
    frame = spec["frame"]
    trim = spec["trim"]
    inner = spec["inner"]
    core = spec["core"]
    bright = spec["core_bright"]
    px = [inner] * (w * h)

    for y in range(h):
        for x in range(w):
            border = x in (0, 15) or y in (0, 15)
            bevel = x in (1, 14) or y in (1, 14)
            corner = (x < 3 or x > 12) and (y < 3 or y > 12)
            dx = abs(x - 7.5)
            dy = abs(y - 7.5)
            dist = (dx * dx + dy * dy) ** 0.5

            if face == "top":
                if border:
                    px[y * w + x] = frame
                elif bevel or corner:
                    px[y * w + x] = trim
                elif dist <= 2.1:
                    px[y * w + x] = bright if dist <= 1.1 else core
                elif 3.3 <= dist <= 4.6:
                    px[y * w + x] = core
                elif x in (7, 8) or y in (7, 8):
                    px[y * w + x] = frame
                else:
                    px[y * w + x] = inner
            elif face == "bottom":
                if border:
                    px[y * w + x] = frame
                elif bevel or corner:
                    px[y * w + x] = frame
                elif (x in (3, 12) or y in (3, 12)) and 3 <= x <= 12 and 3 <= y <= 12:
                    px[y * w + x] = trim
                else:
                    px[y * w + x] = inner
            else:  # side
                if y == 0 or y == 15 or x in (0, 15):
                    px[y * w + x] = frame
                elif y in (1, 14) or corner:
                    px[y * w + x] = trim
                elif 5 <= y <= 10 and 4 <= x <= 11:
                    if y in (7, 8) and 6 <= x <= 9:
                        px[y * w + x] = bright
                    elif (x + y) % 2 == 0 or y in (5, 10):
                        px[y * w + x] = core
                    else:
                        px[y * w + x] = inner
                elif y in (11, 12) and x in (3, 7, 8, 12):
                    px[y * w + x] = (204, 48, 48, 255)  # subtle redstone terminal indicator
                else:
                    px[y * w + x] = frame if (x + y) % 4 == 0 else inner
    return px


def clean_generated_dirs() -> None:
    for rel in ("assets", "data"):
        p = MOD_DIR / rel
        if p.exists():
            shutil.rmtree(p)


def main() -> None:
    clean_generated_dirs()

    all_ids = [f"{NS}:{c['name']}" for c in CHARGERS]
    lang = {
        f"itemGroup.{NS}": "Wireless Chargers",
        f"{NS}.advancement.wireless_charging.title": "Wireless Charging",
        f"{NS}.advancement.wireless_charging.description": "Craft a Basic Wireless Block Charger or Basic Wireless Player Charger.",
        f"{NS}.advancement.no_more_batteries.title": "No More Batteries",
        f"{NS}.advancement.no_more_batteries.description": "Upgrade to an Advanced Wireless Player Charger.",
        f"{NS}.advancement.no_more_cables.title": "No More Cables",
        f"{NS}.advancement.no_more_cables.description": "Upgrade to an Advanced Wireless Block Charger.",
        f"{NS}.charger.redstone_mode.high": "High",
        f"{NS}.charger.redstone_mode.low": "Low",
        f"{NS}.charger.redstone_mode.disabled": "Disabled",
    }

    for spec in CHARGERS:
        name = spec["name"]
        block_id = f"{NS}:{name}"
        lang[f"block.{NS}.{name}"] = spec["display"]

        # 1. Clean-room Horizon block declaration (real block sound ID: minecraft:iron_block)
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json",
            {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 2.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                    "occludes": False,
                },
            },
        )

        # 2. Clean-room 26.4.1 recipe (using vanilla items for standalone compatibility)
        write_json(MOD_DIR / "data" / NS / "recipe" / f"{name}.json", spec["recipe"])

        # 3. Clean-room 26.4.1 block loot table (`condition: {type: ...}` + `modifier: copy_components`)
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
                                "modifier": {
                                    "type": "minecraft:copy_components",
                                    "include": ["minecraft:custom_data"],
                                    "source": "block_entity",
                                },
                                "name": block_id,
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{name}",
            },
        )

        # 4. Clean-room procedural textures (top, side, bottom)
        for face in ("top", "side", "bottom"):
            write_rgba_png(
                MOD_DIR / "assets" / NS / "textures" / "block" / f"{name}_{face}.png",
                16,
                16,
                make_charger_texture(spec, face),
            )

        # 5. Clean-room blockstate, block model, item model, and 26.4.1 item definition
        write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{name}.json",
            {"variants": {"": {"model": f"{NS}:block/{name}"}}},
        )
        write_json(
            MOD_DIR / "assets" / NS / "models" / "block" / f"{name}.json",
            {
                "parent": "minecraft:block/cube_bottom_top",
                "textures": {
                    "top": f"{NS}:block/{name}_top",
                    "side": f"{NS}:block/{name}_side",
                    "bottom": f"{NS}:block/{name}_bottom",
                    "particle": f"{NS}:block/{name}_side",
                },
            },
        )
        write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{name}.json",
            {"parent": f"{NS}:block/{name}"},
        )
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"}},
        )

    # 6. Clean-room vanilla mineable tags
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": all_ids},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "needs_stone_tool.json",
        {"replace": False, "values": all_ids},
    )

    # 7. Clean-room advancements matching upstream progression
    write_json(
        MOD_DIR / "data" / NS / "advancement" / "wireless_charging.json",
        {
            "display": {
                "icon": {"id": f"{NS}:basic_wireless_block_charger"},
                "title": {"translate": f"{NS}.advancement.wireless_charging.title"},
                "description": {"translate": f"{NS}.advancement.wireless_charging.description"},
                "frame": "task",
                "background": "minecraft:textures/block/redstone_block.png",
                "show_toast": True,
                "announce_to_chat": True,
                "hidden": False,
            },
            "criteria": {
                "has_player_charger": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": f"{NS}:basic_wireless_player_charger"}]},
                },
                "has_block_charger": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": f"{NS}:basic_wireless_block_charger"}]},
                },
            },
            "requirements": [["has_player_charger", "has_block_charger"]],
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "advancement" / "no_more_batteries.json",
        {
            "parent": f"{NS}:wireless_charging",
            "display": {
                "icon": {"id": f"{NS}:advanced_wireless_player_charger"},
                "title": {"translate": f"{NS}.advancement.no_more_batteries.title"},
                "description": {"translate": f"{NS}.advancement.no_more_batteries.description"},
                "frame": "task",
                "show_toast": True,
                "announce_to_chat": True,
                "hidden": False,
            },
            "criteria": {
                "has_charger": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": f"{NS}:advanced_wireless_player_charger"}]},
                }
            },
            "requirements": [["has_charger"]],
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "advancement" / "no_more_cables.json",
        {
            "parent": f"{NS}:wireless_charging",
            "display": {
                "icon": {"id": f"{NS}:advanced_wireless_block_charger"},
                "title": {"translate": f"{NS}.advancement.no_more_cables.title"},
                "description": {"translate": f"{NS}.advancement.no_more_cables.description"},
                "frame": "task",
                "show_toast": True,
                "announce_to_chat": True,
                "hidden": False,
            },
            "criteria": {
                "has_charger": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": f"{NS}:advanced_wireless_block_charger"}]},
                }
            },
            "requirements": [["has_charger"]],
        },
    )

    # 7b. Clean-room 26.4.1 recipe unlock advancements (matching upstream recipes/misc/*)
    recipe_triggers = [
        ("basic_wireless_block_charger", "minecraft:ender_pearl"),
        ("basic_wireless_player_charger", "minecraft:ender_pearl"),
        ("advanced_wireless_block_charger", f"{NS}:basic_wireless_block_charger"),
        ("advanced_wireless_player_charger", f"{NS}:basic_wireless_player_charger"),
    ]
    for name, trigger_item in recipe_triggers:
        recipe_id = f"{NS}:{name}"
        write_json(
            MOD_DIR / "data" / NS / "advancement" / "recipes" / "misc" / f"{name}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": {
                    "has_the_recipe": {
                        "trigger": "minecraft:recipe_unlocked",
                        "conditions": {"recipes": recipe_id},
                    },
                    "recipe_condition": {
                        "trigger": "minecraft:inventory_changed",
                        "conditions": {"items": [{"items": trigger_item}]},
                    },
                },
                "requirements": [["has_the_recipe", "recipe_condition"]],
                "rewards": {"recipes": [recipe_id]},
            },
        )

    # 8. Clean-room en_us.json
    write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", lang)

    print(f"[CLEAN-ROOM ARR] Generated {len(CHARGERS)} blocks/items, 4 recipes, 4 loot tables, 7 advancements, 2 tags, 12 procedural PNG textures.")


if __name__ == "__main__":
    main()
