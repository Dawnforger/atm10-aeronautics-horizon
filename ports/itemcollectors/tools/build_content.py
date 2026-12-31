#!/usr/bin/env python3
"""Generate 100% clean-room mod/assets overrides and mod/data for Item Collectors.

Asset policy: CLEAN_ROOM_ORIGINAL
- Upstream textures, 13-element hollow pedestal models, blockstates, and
  assets/minecraft/atlases/blocks.json are layered passively via [[jar]] in
  horizon-mod.toml (verified SHA-512).
- ZERO upstream files are copied into mod/assets/.
- Only clean-room MC 26.4.1 items/*.json pointers, the 1-line item model fix
  for advanced_collector (upstream 1.1.10 accidentally parented basic_collector),
  and clean-room en_us.json lang keys are generated here.
- Generates Horizon 26.4.1 block definitions (with exact 6-way rotated 13-box
  VoxelShapes matching CollectorBlock.SHAPES), standalone-craftable shaped
  recipes, self-drop loot tables, recipe advancements, and pickaxe tag.
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "itemcollectors"
FACINGS = ["down", "up", "north", "south", "west", "east"]

# Exact 13-box pedestal + crystal cage shape in pixel units (0..16) for facing=down,
# matching CollectorBlock.SHAPE in Item Collectors 1.1.10.
BASE_BOXES_PX = [
    (3.0, 0.0, 3.0, 13.0, 1.0, 13.0),
    (5.0, 1.0, 5.0, 11.0, 2.0, 11.0),
    (6.0, 2.0, 6.0, 10.0, 5.0, 10.0),
    (5.0, 5.0, 5.0, 11.0, 6.0, 11.0),
    (5.0, 6.0, 5.0, 6.0, 11.0, 6.0),
    (5.0, 6.0, 10.0, 6.0, 11.0, 11.0),
    (10.0, 6.0, 5.0, 11.0, 11.0, 6.0),
    (10.0, 6.0, 10.0, 11.0, 11.0, 11.0),
    (6.0, 10.0, 5.0, 10.0, 11.0, 6.0),
    (6.0, 10.0, 10.0, 10.0, 11.0, 11.0),
    (5.0, 10.0, 6.0, 6.0, 11.0, 10.0),
    (10.0, 10.0, 6.0, 11.0, 11.0, 10.0),
    (6.0, 6.0, 6.0, 10.0, 10.0, 10.0),
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def rotated_boxes(facing: str) -> list[list[float]]:
    out: list[list[float]] = []
    for x0, y0, z0, x1, y1, z1 in BASE_BOXES_PX:
        if facing == "down":
            rx0, ry0, rz0, rx1, ry1, rz1 = x0, y0, z0, x1, y1, z1
        elif facing == "up":
            rx0, ry0, rz0, rx1, ry1, rz1 = x0, 16.0 - y1, z0, x1, 16.0 - y0, z1
        elif facing == "north":
            rx0, ry0, rz0, rx1, ry1, rz1 = x0, z0, y0, x1, z1, y1
        elif facing == "south":
            rx0, ry0, rz0, rx1, ry1, rz1 = x0, z0, 16.0 - y1, x1, z1, 16.0 - y0
        elif facing == "west":
            rx0, ry0, rz0, rx1, ry1, rz1 = y0, x0, z0, y1, x1, z1
        elif facing == "east":
            rx0, ry0, rz0, rx1, ry1, rz1 = 16.0 - y1, x0, z0, 16.0 - y0, x1, z1
        else:
            raise ValueError(f"Unknown facing: {facing}")
        out.append([rx0 / 16.0, ry0 / 16.0, rz0 / 16.0, rx1 / 16.0, ry1 / 16.0, rz1 / 16.0])
    return out


def collector_block_def() -> dict:
    """Horizon 26.4.1 block definition matching CollectorBlock properties and SHAPES."""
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
            "map_color": 29,
            "sounds": "minecraft:stone",
            "requires_tool": True,
            "occludes": False,
        },
        "shapes": {
            "properties": ["facing"],
            "values": {f: rotated_boxes(f) for f in FACINGS},
        },
    }


def self_drop_loot_table(name: str) -> dict:
    item_id = f"{NS}:{name}"
    return {
        "type": "minecraft:block",
        "random_sequence": f"{NS}:blocks/{name}",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": item_id}],
            }
        ],
    }


def main() -> None:
    # Clean previously generated directories so no stale procedural assets linger.
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    # Clean-room 26.4.1 item definitions pointing at [[jar]] block models
    # (also fixes upstream's bug where advanced_collector's item model parented basic_collector).
    for name in ("basic_collector", "advanced_collector"):
        block_model = f"{NS}:block/{name}"

        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": block_model}},
        )

        # Horizon 26.4.1 block definition + self-drop loot table
        write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json", collector_block_def())
        write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{name}.json", self_drop_loot_table(name))

    # Clean-room 1-line redirect for un-namespaced "parent": "block/block" in upstream [[jar]] collector.json
    # (guards namespace-scoped bare parent lookup and clears scaffold/texture_audit.py:296).
    write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "block.json",
        {"parent": "minecraft:block/block"},
    )

    # Fix upstream 1.1.10 item model typo (clean-room 1-line JSON).
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "advanced_collector.json",
        {"parent": f"{NS}:block/advanced_collector"},
    )

    # Complete clean-room English language file (covers both standard 26.4.1 keys and mod keys).
    write_json(
        MOD_DIR / "assets" / NS / "lang" / "en_us.json",
        {
            "block.itemcollectors.basic_collector": "Basic Item Collector",
            "block.itemcollectors.advanced_collector": "Advanced Item Collector",
            "item.itemcollectors.basic_collector": "Basic Item Collector",
            "item.itemcollectors.advanced_collector": "Advanced Item Collector",
            "itemcollectors.block.basic_collector": "Basic Item Collector",
            "itemcollectors.block.advanced_collector": "Advanced Item Collector",
            "itemcollectors.basic_collector.info": "Collects dropped items within its configured area",
            "itemcollectors.basic_collector.info.range": "Range: %s blocks",
            "itemcollectors.advanced_collector.info": "Collects dropped items with configurable filtering",
            "gui.itemcollectors.basic_collector.range": "Range (%1$dx%2$dx%3$d)",
            "gui.itemcollectors.basic_collector.range.increase": "Increase Range",
            "gui.itemcollectors.basic_collector.range.decrease": "Decrease Range",
            "gui.itemcollectors.advanced_collector.whitelist.on": "Whitelist",
            "gui.itemcollectors.advanced_collector.whitelist.off": "Blacklist",
            "gui.itemcollectors.advanced_collector.durability.on": "Match Data",
            "gui.itemcollectors.advanced_collector.durability.off": "Ignore Data",
            "gui.itemcollectors.advanced_collector.filter": "Filter",
            "gui.itemcollectors.advanced_collector.show_area.on": "Area Visible",
            "gui.itemcollectors.advanced_collector.show_area.off": "Area Hidden",
            "itemcollectors.advancement.recipes/misc/basic_collector.title": "Basic Item Collector",
            "itemcollectors.advancement.recipes/misc/basic_collector.description": "Craft a Basic Item Collector",
            "itemcollectors.advancement.recipes/misc/advanced_collector.title": "Advanced Item Collector",
            "itemcollectors.advancement.recipes/misc/advanced_collector.description": "Craft an Advanced Item Collector",
        },
    )

    # Recipes (26.4.1 format; uses vanilla minecraft:ender_pearl / minecraft:obsidian so recipes
    # remain craftable standalone in Horizon without an external c: tag pack).
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "basic_collector.json",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": [" A ", " B ", "BBB"],
            "key": {
                "A": {"item": "minecraft:ender_pearl"},
                "B": {"item": "minecraft:obsidian"},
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
                "C": {"item": "minecraft:obsidian"},
            },
            "result": {"id": f"{NS}:advanced_collector"},
        },
    )

    # Recipe unlock advancements (upstream translation keys, vanilla trigger item).
    write_json(
        MOD_DIR / "data" / NS / "advancement" / "recipes" / "misc" / "basic_collector.json",
        {
            "parent": "minecraft:recipes/root",
            "display": {
                "icon": {"id": f"{NS}:basic_collector"},
                "title": {"translate": "itemcollectors.advancement.recipes/misc/basic_collector.title"},
                "description": {"translate": "itemcollectors.advancement.recipes/misc/basic_collector.description"},
                "frame": "task",
                "show_toast": False,
                "announce_to_chat": False,
                "hidden": False,
            },
            "criteria": {
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {"recipes": f"{NS}:basic_collector"},
                },
                "recipe_condition": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "minecraft:ender_pearl"}]},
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
                "title": {"translate": "itemcollectors.advancement.recipes/misc/advanced_collector.title"},
                "description": {"translate": "itemcollectors.advancement.recipes/misc/advanced_collector.description"},
                "frame": "task",
                "show_toast": False,
                "announce_to_chat": False,
                "hidden": False,
            },
            "criteria": {
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {"recipes": f"{NS}:advanced_collector"},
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

    print("[CLEAN_ROOM_ORIGINAL] Generated clean-room overlays (2 items/*.json, 1 item model fix, en_us.json) and data (2 blocks w/ 13-box shapes, 2 recipes, 2 loot tables, 2 advancements, 1 pickaxe tag).")


if __name__ == "__main__":
    main()
