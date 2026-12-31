#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and item-model pointers for FTB Quests.

Asset policy: CLEAN_ROOM_ORIGINAL
- Upstream textures, models, blockstates, atlases, and lang files are NEVER copied
  into mod/assets/ or the .hmod. They are layered passively from the player's local
  jar via [[jar]] in mod/horizon-mod.toml (client-only take prefixes).
- All files generated under mod/data/ and mod/assets/ftbquests/items/ are clean-room
  Horizon 26.4.1 schema definitions matching FTB Quests 2101.1.30 IDs and crafting.
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "ftbquests"


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


# (block_id, template, has_item, properties)
BLOCKS = [
    (
        "barrier",
        "minecraft:glass",
        True,
        {
            "hardness": -1.0,
            "explosion_resistance": 6000000.0,
            "sounds": "minecraft:glass",
            "requires_tool": False,
            "occludes": False,
            "push_reaction": "IMMOVEABLE",
        },
    ),
    (
        "stage_barrier",
        "minecraft:glass",
        True,
        {
            "hardness": -1.0,
            "explosion_resistance": 6000000.0,
            "sounds": "minecraft:glass",
            "requires_tool": False,
            "occludes": False,
            "push_reaction": "IMMOVEABLE",
        },
    ),
    (
        "detector",
        "minecraft:stone",
        True,
        {
            "hardness": 0.3,
            "explosion_resistance": 0.3,
            "sounds": "minecraft:stone",
            "requires_tool": False,
        },
    ),
    (
        "loot_crate_opener",
        "minecraft:oak_planks",
        True,
        {
            "hardness": 1.8,
            "explosion_resistance": 1.8,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        },
    ),
    (
        "screen_1",
        "minecraft:white_glazed_terracotta",
        True,
        {
            "hardness": 0.3,
            "explosion_resistance": 0.3,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "push_reaction": "IMMOVEABLE",
        },
    ),
    (
        "screen_3",
        "minecraft:white_glazed_terracotta",
        True,
        {
            "hardness": 0.3,
            "explosion_resistance": 0.3,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "push_reaction": "IMMOVEABLE",
        },
    ),
    (
        "screen_5",
        "minecraft:white_glazed_terracotta",
        True,
        {
            "hardness": 0.3,
            "explosion_resistance": 0.3,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "push_reaction": "IMMOVEABLE",
        },
    ),
    (
        "screen_7",
        "minecraft:white_glazed_terracotta",
        True,
        {
            "hardness": 0.3,
            "explosion_resistance": 0.3,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "push_reaction": "IMMOVEABLE",
        },
    ),
    (
        "aux_task_screen",
        "minecraft:white_glazed_terracotta",
        False,
        {
            "hardness": 0.3,
            "explosion_resistance": 0.3,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "push_reaction": "IMMOVEABLE",
        },
    ),
]

# Standalone (non-block) items
ITEMS = [
    ("book", {"template": "minecraft:book", "max_stack_size": 1}),
    ("lootcrate", {"template": "minecraft:bundle", "rarity": "uncommon"}),
    ("task_screen_configurator", {"template": "minecraft:stick", "max_stack_size": 1}),
    ("missing_item", {"template": "minecraft:paper"}),
    ("custom_icon", {"template": "minecraft:paper"}),
]

# All 13 items that appear in the creative tab and need 26.4.1 item model defs
ALL_ITEMS = [
    "book",
    "lootcrate",
    "task_screen_configurator",
    "missing_item",
    "custom_icon",
    "barrier",
    "stage_barrier",
    "detector",
    "loot_crate_opener",
    "screen_1",
    "screen_3",
    "screen_5",
    "screen_7",
]

# Clean-room MC 26.4.1 crafting recipes matching FTB Quests 2101.1.30
RECIPES = {
    "book": {
        "type": "minecraft:crafting_shapeless",
        "group": "ftbquests:book",
        "category": "misc",
        "ingredients": ["minecraft:book", "#minecraft:stone_crafting_materials"],
        "result": {"id": "ftbquests:book", "count": 1},
    },
    "loot_crate_opener": {
        "type": "minecraft:crafting_shaped",
        "group": "ftbquests:loot_crate_opener",
        "category": "misc",
        "pattern": ["PCP", "PBP", "PPP"],
        "key": {
            "B": "minecraft:book",
            "P": "#minecraft:planks",
            "C": "minecraft:stone_pickaxe",
        },
        "result": {"id": "ftbquests:loot_crate_opener", "count": 1},
    },
    "screen_1": {
        "type": "minecraft:crafting_shaped",
        "group": "ftbquests:screen",
        "category": "misc",
        "pattern": ["CCC", "CBC", "CCC"],
        "key": {
            "B": "minecraft:book",
            "C": "minecraft:stone",
        },
        "result": {"id": "ftbquests:screen_1", "count": 1},
    },
    "screen_3": {
        "type": "minecraft:crafting_shaped",
        "group": "ftbquests:screen",
        "category": "misc",
        "pattern": ["CCC", "CCC", "CCC"],
        "key": {
            "C": "ftbquests:screen_1",
        },
        "result": {"id": "ftbquests:screen_3", "count": 1},
    },
    "screen_5": {
        "type": "minecraft:crafting_shaped",
        "group": "ftbquests:screen",
        "category": "misc",
        "pattern": ["3C3", "CCC", "CCC"],
        "key": {
            "3": "ftbquests:screen_3",
            "C": "ftbquests:screen_1",
        },
        "result": {"id": "ftbquests:screen_5", "count": 1},
    },
    "screen_7": {
        "type": "minecraft:crafting_shaped",
        "group": "ftbquests:screen",
        "category": "misc",
        "pattern": ["353", "CCC", "CCC"],
        "key": {
            "3": "ftbquests:screen_3",
            "5": "ftbquests:screen_5",
            "C": "ftbquests:screen_1",
        },
        "result": {"id": "ftbquests:screen_7", "count": 1},
    },
    "task_screen_configurator": {
        "type": "minecraft:crafting_shaped",
        "group": "ftbquests:screen",
        "category": "misc",
        "pattern": [" S", "T "],
        "key": {
            "S": "ftbquests:screen_1",
            "T": "minecraft:stick",
        },
        "result": {"id": "ftbquests:task_screen_configurator", "count": 1},
    },
}

LOOT_BLOCKS = ["loot_crate_opener", "screen_1", "screen_3", "screen_5", "screen_7"]


def block_self_drop_loot(block_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": f"{NS}:{block_id}",
                    }
                ],
                "rolls": 1,
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id}",
    }


# Clean-room blockstate overrides for blocks whose vanilla template has no state properties
# (prevents silent fallback cubes caused by upstream open=false/true & powered=false/true).
BLOCKSTATE_OVERRIDES = {
    "barrier": {"variants": {"": {"model": f"{NS}:block/barrier"}}},
    "stage_barrier": {"variants": {"": {"model": f"{NS}:block/barrier"}}},
    "detector": {"variants": {"": {"model": f"{NS}:block/detector"}}},
}

# Non-GUI block/item textures referenced by ftbquests models + upstream tasks/ directory.
ATLAS_TEXTURES = [
    f"{NS}:block/barrier",
    f"{NS}:block/barrier_open",
    f"{NS}:block/detector",
    f"{NS}:block/detector_on",
    f"{NS}:block/loot_crate_opener",
    f"{NS}:block/screen_front",
    f"{NS}:block/screen_side",
    f"{NS}:item/book",
    f"{NS}:item/missing_item",
    f"{NS}:item/task_screen_configurator",
    f"{NS}:item/lootcrate/front",
    f"{NS}:item/lootcrate/front_outline",
    f"{NS}:item/lootcrate/side",
    f"{NS}:item/lootcrate/side_outline",
    f"{NS}:item/lootcrate/top",
    f"{NS}:item/lootcrate/top_outline",
]


def main() -> None:
    data_dir = MOD_DIR / "data"
    assets_dir = MOD_DIR / "assets"
    for d in (data_dir, assets_dir):
        if d.exists():
            shutil.rmtree(d)

    # 1. Blocks
    for block_id, template, has_item, props in BLOCKS:
        decl = {
            "template": template,
            "item": has_item,
            "properties": props,
        }
        write_json(data_dir / NS / "horizon" / "block" / f"{block_id}.json", decl)

    # 2. Standalone items
    for item_id, decl in ITEMS:
        write_json(data_dir / NS / "horizon" / "item" / f"{item_id}.json", decl)

    # 3. Creative tab
    write_json(
        data_dir / NS / "horizon" / "creative_tab" / "ftbquests.json",
        {
            "title": "itemGroup.ftbquests.ftbquests",
            "icon": "ftbquests:book",
            "items": [f"{NS}:{item_id}" for item_id in ALL_ITEMS],
        },
    )

    # 4. Clean-room 26.4.1 recipes
    for recipe_id, recipe in RECIPES.items():
        write_json(data_dir / NS / "recipe" / f"{recipe_id}.json", recipe)

    # 5. Block loot tables (self-drop; copy_components custom codecs noted as gap)
    for block_id in LOOT_BLOCKS:
        write_json(
            data_dir / NS / "loot_table" / "blocks" / f"{block_id}.json",
            block_self_drop_loot(block_id),
        )

    # 6. Tags (26.4.1 singular `block` folder)
    write_json(data_dir / NS / "tags" / "entity_type" / "no_loot_crates.json", {"values": []})
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
        {"replace": False, "values": ["ftbquests:loot_crate_opener"]},
    )
    screen_blocks = [
        "ftbquests:screen_1",
        "ftbquests:screen_3",
        "ftbquests:screen_5",
        "ftbquests:screen_7",
        "ftbquests:aux_task_screen",
    ]
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": screen_blocks},
    )
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "needs_iron_tool.json",
        {"replace": False, "values": screen_blocks},
    )
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "needs_stone_tool.json",
        {"replace": False, "values": ["ftbquests:loot_crate_opener"]},
    )

    # 7. Clean-room 26.4.1 item model definition pointers (zero upstream bytes copied;
    #    target models/textures resolve at client runtime from [[jar]] local layer).
    for item_id in ALL_ITEMS:
        write_json(
            assets_dir / NS / "items" / f"{item_id}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{item_id}"}},
        )

    # 8. Clean-room blockstate overrides matching empty-schema vanilla templates.
    for block_id, bs_json in BLOCKSTATE_OVERRIDES.items():
        write_json(assets_dir / NS / "blockstates" / f"{block_id}.json", bs_json)

    # 9. Clean-room blocks atlas listing all referenced non-GUI textures + upstream tasks/.
    write_json(
        assets_dir / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:directory", "source": "tasks", "prefix": "tasks/"},
                *[{"type": "minecraft:single", "resource": tex} for tex in ATLAS_TEXTURES],
            ]
        },
    )

    print(
        f"[CLEAN_ROOM_ORIGINAL] Generated clean-room declarations: "
        f"{len(BLOCKS)} blocks, {len(ITEMS)} standalone items, {len(RECIPES)} recipes, "
        f"{len(LOOT_BLOCKS)} loot tables, 5 tags, {len(ALL_ITEMS)} 26.4.1 item-model pointers, "
        f"{len(BLOCKSTATE_OVERRIDES)} blockstate overrides, 1 blocks atlas ({len(ATLAS_TEXTURES)} sprites). "
        f"Zero upstream assets copied."
    )


if __name__ == "__main__":
    main()
