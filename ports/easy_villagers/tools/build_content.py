#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content data for Easy Villagers.

Asset policy: ARR_USE_JAR
- NEVER extracts textures, models, sounds, or lang files from the source jar.
- Client-side visual/lang/sound assets come from the player's local jar via
  `[[jar]]` (`take = ["assets/easy_villagers"]`) in `mod/horizon-mod.toml`.
- Generates clean-room block/item/creative-tab declarations, MC 26.4.1
  recipes, loot tables, tags, and minimal 26.4.1 item model pointer files.
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path
import sys

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/easy-villagers-neoforge-1.21.1-1.1.49.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "easy_villagers"

BLOCKS = [
    ("trader", "minecraft:iron_block", 2.5, 2.5),
    ("auto_trader", "minecraft:iron_block", 2.5, 2.5),
    ("farmer", "minecraft:iron_block", 2.5, 2.5),
    ("breeder", "minecraft:iron_block", 2.5, 2.5),
    ("converter", "minecraft:iron_block", 2.5, 2.5),
    ("iron_farm", "minecraft:iron_block", 2.5, 2.5),
    ("incubator", "minecraft:iron_block", 2.5, 2.5),
    ("inventory_viewer", "minecraft:iron_block", 2.5, 2.5),
]

ALL_ITEMS = [f"{NS}:villager"] + [f"{NS}:{b}" for b, _, _, _ in BLOCKS]

RECIPES = {
    "trader": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GGG", "GRG", "III"],
        "key": {
            "G": "minecraft:glass_pane",
            "I": "minecraft:iron_ingot",
            "R": "minecraft:redstone",
        },
        "result": {"id": f"{NS}:trader", "count": 1},
    },
    "auto_trader": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GGG", "GRG", "INI"],
        "key": {
            "G": "minecraft:glass_pane",
            "I": "minecraft:iron_ingot",
            "R": "minecraft:redstone",
            "N": "minecraft:netherite_ingot",
        },
        "result": {"id": f"{NS}:auto_trader", "count": 1},
    },
    "farmer": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GGG", "GWG", "IDI"],
        "key": {
            "G": "minecraft:glass_pane",
            "I": "minecraft:iron_ingot",
            "D": "minecraft:dirt",
            "W": "minecraft:water_bucket",
        },
        "result": {"id": f"{NS}:farmer", "count": 1},
    },
    "breeder": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GGG", "GBG", "IWI"],
        "key": {
            "G": "minecraft:glass_pane",
            "I": "minecraft:iron_ingot",
            "B": "#minecraft:beds",
            "W": "#minecraft:planks",
        },
        "result": {"id": f"{NS}:breeder", "count": 1},
    },
    "converter": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GGG", "GFG", "ICI"],
        "key": {
            "G": "minecraft:glass_pane",
            "I": "minecraft:iron_ingot",
            "F": "minecraft:rotten_flesh",
            "C": "minecraft:mossy_cobblestone",
        },
        "result": {"id": f"{NS}:converter", "count": 1},
    },
    "iron_farm": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GGG", "GLG", "ISI"],
        "key": {
            "G": "minecraft:glass_pane",
            "I": "minecraft:iron_ingot",
            "S": "minecraft:stone",
            "L": "minecraft:lava_bucket",
        },
        "result": {"id": f"{NS}:iron_farm", "count": 1},
    },
    "incubator": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GGG", "G G", "IWI"],
        "key": {
            "G": "minecraft:glass_pane",
            "I": "minecraft:iron_ingot",
            "W": "minecraft:white_wool",
        },
        "result": {"id": f"{NS}:incubator", "count": 1},
    },
}


def ensure_clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    # Ensure external [[jar]] reference is wired for client-only ARR assets.
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest and JAR_PATH.exists():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])

    # Reset generated clean-room directories (never touch upstream assets).
    ensure_clean_dir(MOD_DIR / "data")
    ensure_clean_dir(MOD_DIR / "assets")

    # 1. Horizon block declarations (facing=north|south|east|west matches upstream blockstates 1:1).
    for block_id, sound_block, hardness, resistance in BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json",
            {
                "template": "minecraft:white_glazed_terracotta",
                "item": True,
                "properties": {
                    "hardness": hardness,
                    "explosion_resistance": resistance,
                    "sounds": sound_block,
                    "requires_tool": False,
                    "occludes": False,
                },
            },
        )

    # 2. Horizon item declaration for the carried villager item.
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "villager.json",
        {
            "template": "minecraft:egg",
            "max_stack_size": 1,
        },
    )

    # 3. Creative tab declaration (matches upstream en_us.json itemGroup.easy_villagers).
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "easy_villagers.json",
        {
            "title": "Easy Villagers",
            "icon": f"{NS}:villager",
            "items": ALL_ITEMS,
        },
    )

    # 4. Clean-room MC 26.4.1 recipes (all 7 craftable blocks; inventory_viewer is uncraftable upstream too).
    for recipe_id, recipe_data in RECIPES.items():
        cc.write_json(MOD_DIR / "data" / NS / "recipe" / f"{recipe_id}.json", recipe_data)

    # 5. Clean-room MC 26.4.1 block loot tables (pool-level singular condition, int rolls, no bonus_rolls).
    for recipe_id in RECIPES:
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{recipe_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {
                            "type": "minecraft:survives_explosion",
                        },
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{recipe_id}",
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{recipe_id}",
            },
        )

    # 6. Tags (exact namespace rules: own namespace + minecraft tag).
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "invalid_farmer_crop.json",
        {
            "replace": False,
            "values": [
                {"id": "farmersdelight:tomato_seeds", "required": False},
            ],
        },
    )
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "replace": False,
            "values": [f"{NS}:{b}" for b, _, _, _ in BLOCKS],
        },
    )

    # 7. Clean-room block atlas entry so the [[jar]] frame texture (farm.png) is stitched.
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {
                    "type": "minecraft:single",
                    "resource": f"{NS}:block/farm",
                }
            ],
        },
    )

    # 8. Clean-room MC 26.4.1 item model definitions.
    # Upstream models/item/*.json all use "parent": "builtin/entity", which has no static geometry.
    # Point block items directly at their 3D block models and the carried villager at vanilla's egg icon.
    for block_id, _, _, _ in BLOCKS:
        cc.write_json(
            MOD_DIR / "assets" / NS / "items" / f"{block_id}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"{NS}:block/{block_id}",
                }
            },
        )
    cc.write_json(
        MOD_DIR / "assets" / NS / "items" / "villager.json",
        {
            "model": {
                "type": "minecraft:model",
                "model": "minecraft:item/villager_spawn_egg",
            }
        },
    )

    print(
        f"[ARR_USE_JAR] Generated clean-room data: blocks={len(BLOCKS)} items=1 "
        f"recipes={len(RECIPES)} loot={len(RECIPES)} tags=2 atlases=1 item_defs={len(ALL_ITEMS)} "
        f"(zero upstream assets copied)"
    )


if __name__ == "__main__":
    main()
