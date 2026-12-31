#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and item-model pointers for Pylons.

Asset policy: CLEAN_ROOM_ORIGINAL
- Upstream textures, models, sounds, and lang files are NEVER copied into mod/assets/.
- Client assets are wired via [[jar]] in mod/horizon-mod.toml taking only ["assets/pylons"].
- All data/ declarations, recipes, loot tables, tags, and item-model pointers are generated clean-room.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/pylons-1.21.1-5.4.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

PYLON_BLOCKS = [
    "expulsion_pylon",
    "harvester_pylon",
    "infusion_pylon",
    "interdiction_pylon",
    "protection_pylon",
]

FILTER_ITEMS = [
    "block_filter",
    "lifeless_filter",
    "mob_filter",
    "player_filter",
    "potion_filter",
]

# Clean-room crafting recipes matching Pylons ATM10A recipes, normalized to Horizon 26.4.1
# string-ingredient format and vanilla item IDs (no unresolved NeoForge c: tags).
SHAPED_RECIPES: dict[str, tuple[list[str], dict[str, str], str]] = {
    "expulsion_pylon": (
        ["qqq", "idi", "bbb"],
        {
            "q": "minecraft:quartz_slab",
            "i": "minecraft:iron_bars",
            "d": "minecraft:diamond_block",
            "b": "minecraft:polished_blackstone",
        },
        "pylons:expulsion_pylon",
    ),
    "harvester_pylon": (
        ["qqq", "idi", "bbb"],
        {
            "q": "minecraft:quartz_slab",
            "i": "minecraft:iron_bars",
            "d": "minecraft:hay_block",
            "b": "minecraft:polished_blackstone",
        },
        "pylons:harvester_pylon",
    ),
    "infusion_pylon": (
        ["qqq", "idi", "bbb"],
        {
            "q": "minecraft:quartz_slab",
            "i": "minecraft:iron_bars",
            "d": "minecraft:emerald_block",
            "b": "minecraft:polished_blackstone",
        },
        "pylons:infusion_pylon",
    ),
    "interdiction_pylon": (
        ["qqq", "idi", "bbb"],
        {
            "q": "minecraft:quartz_slab",
            "i": "minecraft:iron_bars",
            "d": "minecraft:netherite_block",
            "b": "minecraft:polished_blackstone",
        },
        "pylons:interdiction_pylon",
    ),
    "protection_pylon": (
        ["qqq", "idi", "bbb"],
        {
            "q": "minecraft:quartz_slab",
            "i": "minecraft:iron_bars",
            "d": "minecraft:honeycomb_block",
            "b": "minecraft:polished_blackstone",
        },
        "pylons:protection_pylon",
    ),
    "block_filter": (
        ["tct", "gdg", "ggg"],
        {
            "t": "minecraft:cyan_terracotta",
            "c": "minecraft:green_dye",
            "g": "minecraft:glass",
            "d": "minecraft:honeycomb",
        },
        "pylons:block_filter",
    ),
    "lifeless_filter": (
        ["tct", "gdg", "ggg"],
        {
            "t": "minecraft:cyan_terracotta",
            "c": "minecraft:green_dye",
            "g": "minecraft:glass",
            "d": "minecraft:nether_star",
        },
        "pylons:lifeless_filter",
    ),
    "mob_filter": (
        ["tct", "gdg", "ggg"],
        {
            "t": "minecraft:cyan_terracotta",
            "c": "minecraft:green_dye",
            "g": "minecraft:glass",
            "d": "minecraft:netherite_ingot",
        },
        "pylons:mob_filter",
    ),
    "player_filter": (
        ["tct", "gdg", "ggg"],
        {
            "t": "minecraft:cyan_terracotta",
            "c": "minecraft:green_dye",
            "g": "minecraft:glass",
            "d": "minecraft:diamond",
        },
        "pylons:player_filter",
    ),
    "potion_filter": (
        ["tct", "gdg", "ggg"],
        {
            "t": "minecraft:cyan_terracotta",
            "c": "minecraft:green_dye",
            "g": "minecraft:glass",
            "d": "minecraft:emerald",
        },
        "pylons:potion_filter",
    ),
}

CLEAR_RECIPES = ["mob_filter", "player_filter", "potion_filter"]

# Recipe-unlock advancements matching Pylons 5.4.2 (Horizon 26.4.1 schema: singular "recipes" field).
RECIPE_ADVANCEMENTS: dict[str, tuple[str, str]] = {
    "expulsion_pylon": ("has_diamond_block", "minecraft:diamond_block"),
    "harvester_pylon": ("has_hay_block", "minecraft:hay_block"),
    "infusion_pylon": ("has_emerald_block", "minecraft:emerald_block"),
    "interdiction_pylon": ("has_netherite_block", "minecraft:netherite_block"),
    "protection_pylon": ("has_honeycomb_block", "minecraft:honeycomb_block"),
    "block_filter": ("has_protection_pylon", "pylons:protection_pylon"),
    "lifeless_filter": ("has_interdiction_pylon", "pylons:interdiction_pylon"),
    "mob_filter": ("has_interdiction_pylon", "pylons:interdiction_pylon"),
    "player_filter": ("has_expulsion_pylon", "pylons:expulsion_pylon"),
    "potion_filter": ("has_infusion_pylon", "pylons:infusion_pylon"),
    "clear_mob_filter": ("has_mob_filter", "pylons:mob_filter"),
    "clear_player_filter": ("has_player_filter", "pylons:player_filter"),
    "clear_potion_filter": ("has_potion_filter", "pylons:potion_filter"),
}

# Vanilla harvesting recipes matching Pylons' built-in pylons:harvesting entries.
HARVESTING_RECIPES = {
    "nether_wart": ("minecraft:nether_wart", "minecraft:nether_wart", 3),
    "sweet_berry_bush": ("minecraft:sweet_berry_bush", "minecraft:sweet_berries", 2),
}


def reset_generated_dirs() -> None:
    for rel in ("data", "assets"):
        target = MOD_DIR / rel
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def write_blocks() -> None:
    for block_id in PYLON_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / "pylons" / "horizon" / "block" / f"{block_id}.json",
            {
                "template": "minecraft:glass",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 1200.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": False,
                    "occludes": False,
                },
            },
        )
        # Drop-self loot table matching Horizon 26.4.1 schema (int rolls, singular condition).
        cc.write_json(
            MOD_DIR / "data" / "pylons" / "loot_table" / "blocks" / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"pylons:{block_id}"}],
                    }
                ],
                "random_sequence": f"pylons:blocks/{block_id}",
            },
        )
        # Clean-room MC 26.4.1 item model pointer (points at [[jar]] client layer).
        cc.write_item_definition(MOD_DIR, "pylons", block_id)


def write_items() -> None:
    for item_id in FILTER_ITEMS:
        cc.write_json(
            MOD_DIR / "data" / "pylons" / "horizon" / "item" / f"{item_id}.json",
            {
                "template": "minecraft:paper",
                "max_stack_size": 1,
            },
        )
        cc.write_item_definition(MOD_DIR, "pylons", item_id)


def write_creative_tab() -> None:
    cc.write_json(
        MOD_DIR / "data" / "pylons" / "horizon" / "creative_tab" / "pylons.json",
        {
            "title": "itemGroup.pylons",
            "icon": "pylons:expulsion_pylon",
            "items": [f"pylons:{b}" for b in PYLON_BLOCKS] + [f"pylons:{i}" for i in FILTER_ITEMS],
        },
    )


def write_recipes() -> None:
    for name, (pattern, key, result_id) in SHAPED_RECIPES.items():
        cc.write_json(
            MOD_DIR / "data" / "pylons" / "recipe" / f"{name}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "group": "pylons",
                "pattern": pattern,
                "key": key,
                "result": {"id": result_id, "count": 1},
            },
        )
    for filter_id in CLEAR_RECIPES:
        cc.write_json(
            MOD_DIR / "data" / "pylons" / "recipe" / f"clear_{filter_id}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "group": "pylons",
                "ingredients": [f"pylons:{filter_id}"],
                "result": {"id": f"pylons:{filter_id}", "count": 1},
            },
        )
    for name, (block_id, item_id, count) in HARVESTING_RECIPES.items():
        cc.write_json(
            MOD_DIR / "data" / "pylons" / "recipe" / "harvesting" / "minecraft" / f"{name}.json",
            {
                "type": "pylons:harvesting",
                "block": block_id,
                "output": {"id": item_id, "count": count},
            },
        )


def write_advancements() -> None:
    for recipe_name, (criterion, item_id) in RECIPE_ADVANCEMENTS.items():
        recipe_id = f"pylons:{recipe_name}"
        cc.write_json(
            MOD_DIR / "data" / "pylons" / "advancement" / "recipes" / "misc" / f"{recipe_name}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": {
                    criterion: {
                        "conditions": {
                            "items": [
                                {
                                    "items": item_id,
                                }
                            ]
                        },
                        "trigger": "minecraft:inventory_changed",
                    },
                    "has_the_recipe": {
                        "conditions": {
                            "recipes": recipe_id,
                        },
                        "trigger": "minecraft:recipe_unlocked",
                    },
                },
                "requirements": [
                    [
                        "has_the_recipe",
                        criterion,
                    ]
                ],
                "rewards": {
                    "recipes": [recipe_id],
                },
            },
        )


def write_tags() -> None:
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "values": [f"pylons:{b}" for b in PYLON_BLOCKS],
        },
    )


def main() -> None:
    reset_generated_dirs()
    write_blocks()
    write_items()
    write_creative_tab()
    write_recipes()
    write_advancements()
    write_tags()
    print(
        f"[CLEAN_ROOM_ORIGINAL] Generated clean-room data: "
        f"{len(PYLON_BLOCKS)} blocks, {len(FILTER_ITEMS)} items, "
        f"1 creative_tab, {len(SHAPED_RECIPES) + len(CLEAR_RECIPES)} crafting recipes, "
        f"{len(HARVESTING_RECIPES)} harvesting recipes, {len(RECIPE_ADVANCEMENTS)} advancements, "
        f"{len(PYLON_BLOCKS)} loot tables, 1 mineable tag, "
        f"{len(PYLON_BLOCKS) + len(FILTER_ITEMS)} item model pointers. "
        f"Upstream jar assets layered via [[jar]] only (zero ARR assets copied)."
    )


if __name__ == "__main__":
    main()
