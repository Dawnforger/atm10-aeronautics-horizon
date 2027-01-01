#!/usr/bin/env python3
"""Generate 100% clean-room Horizon 26.4.1 data definitions for Utilitarian.

Asset policy: ARR_USE_JAR
- NEVER copies textures, models, sounds, lang files, or any bytes from the upstream jar.
- Writes clean-room Horizon 26.4.1 block/item declarations, creative tab, damage types,
  self-drop loot tables, core crafting recipes, tags, and 3-line item model pointers.
- Wires the player's local jar as a client-only [[jar]] asset layer via `stage_use_jar`.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/utilitarian-1.21.1-0.19.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_UTIL = MOD_DIR / "data" / "utilitarian"
DATA_MC = MOD_DIR / "data" / "minecraft"

TAKE_PREFIXES = ["assets/utilitarian", "assets/minecraft/atlases"]

DYE_COLORS = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
]

# Clean-room block declarations mapping each Utilitarian block to a vanilla template + properties.
CORE_BLOCK_DEFS: dict[str, dict] = {
    "snad": {
        "template": "minecraft:sand",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:sand", "random_ticks": True},
    },
    "red_snad": {
        "template": "minecraft:red_sand",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:sand", "random_ticks": True},
    },
    "soul_snad": {
        "template": "minecraft:soul_sand",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:soul_sand", "random_ticks": True},
    },
    "drit": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:rooted_dirt", "random_ticks": True},
    },
    "grrass": {
        "template": "minecraft:grass_block",
        "properties": {"hardness": 0.6, "explosion_resistance": 0.6, "sounds": "minecraft:grass_block", "random_ticks": True},
    },
    "cursed_grrass": {
        "template": "minecraft:grass_block",
        "properties": {"hardness": 0.6, "explosion_resistance": 0.6, "sounds": "minecraft:grass_block", "random_ticks": True},
    },
    "angel_block": {
        "template": "minecraft:obsidian",
        "properties": {"hardness": 0.1, "explosion_resistance": 6.0, "sounds": "minecraft:glass", "occludes": False},
    },
    "lapis_lamp": {
        "template": "minecraft:redstone_lamp",
        "properties": {"hardness": 0.3, "explosion_resistance": 0.3, "light": 0, "sounds": "minecraft:glass"},
    },
    "inverted_lapis_lamp": {
        "template": "minecraft:redstone_lamp",
        "properties": {"hardness": 0.3, "explosion_resistance": 0.3, "light": 0, "sounds": "minecraft:glass"},
    },
    "inverted_redstone_lamp": {
        "template": "minecraft:redstone_lamp",
        "properties": {"hardness": 0.3, "explosion_resistance": 0.3, "light": 15, "sounds": "minecraft:glass"},
    },
    "sound_muffler": {
        "template": "minecraft:white_wool",
        "properties": {"hardness": 0.8, "explosion_resistance": 0.8, "sounds": "minecraft:white_wool"},
    },
    "fluid_hopper": {
        "template": "minecraft:hopper",
        "properties": {"hardness": 3.0, "explosion_resistance": 4.8, "sounds": "minecraft:iron_block", "occludes": False},
    },
    "redstone_clock": {
        "template": "minecraft:stone",
        "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone"},
    },
    "well_behaved_dropper": {
        "template": "minecraft:dropper",
        "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone"},
    },
    "magnet": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block"},
    },
    "tps_meter": {
        "template": "minecraft:stone",
        "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone"},
    },
    "no_soliciting_banner": {
        "template": "minecraft:white_banner",
        "wall_block": "utilitarian:no_soliciting_wall_banner",
        "properties": {"hardness": 1.0, "explosion_resistance": 1.0, "sounds": "minecraft:oak_planks", "occludes": False},
    },
    "no_soliciting_wall_banner": {
        "template": "minecraft:white_wall_banner",
        "item": False,
        "properties": {"hardness": 1.0, "explosion_resistance": 1.0, "sounds": "minecraft:oak_planks", "occludes": False},
    },
    "no_raider_block": {
        "template": "minecraft:white_wool",
        "properties": {"hardness": 0.8, "explosion_resistance": 0.8, "sounds": "minecraft:white_wool"},
    },
}

# Clean-room item declarations.
ITEM_DEFS: dict[str, dict] = {
    "tiny_coal": {
        "template": "minecraft:coal",
        "max_stack_size": 64,
        "components": {
            "minecraft:cooking_fuel": {"burn_time": 200, "speed_multiplier": 1.0},
        },
    },
    "tiny_charcoal": {
        "template": "minecraft:charcoal",
        "max_stack_size": 64,
        "components": {
            "minecraft:cooking_fuel": {"burn_time": 200, "speed_multiplier": 1.0},
        },
    },
    "trowel": {
        "template": "minecraft:iron_shovel",
        "max_stack_size": 1,
        "components": {
            "!minecraft:max_damage": {},
            "!minecraft:tool": {},
        },
    },
    "unname_tag": {
        "template": "minecraft:name_tag",
        "max_stack_size": 64,
    },
    "slime_bucket": {
        "template": "minecraft:bucket",
        "max_stack_size": 1,
    },
    "restraining_order": {
        "template": "minecraft:paper",
        "max_stack_size": 1,
    },
}


def write_block_loot_table(block_name: str, drop_item: str | None = None) -> None:
    """Emit MC 26.4.1 block loot table (int rolls, condition.type object)."""
    cc.write_json(
        DATA_UTIL / "loot_table" / "blocks" / f"{block_name}.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": drop_item or f"utilitarian:{block_name}",
                        }
                    ],
                }
            ],
            "random_sequence": f"utilitarian:blocks/{block_name}",
        },
    )


def write_silk_touch_loot_table(block_name: str, fallback_item: str) -> None:
    """Emit MC 26.4.1 Silk Touch block loot table (matches vanilla 26.4.1 grass_block.json)."""
    cc.write_json(
        DATA_UTIL / "loot_table" / "blocks" / f"{block_name}.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [
                        {
                            "type": "minecraft:alternatives",
                            "children": [
                                {
                                    "type": "minecraft:item",
                                    "condition": "minecraft:tool/can_silk_touch",
                                    "name": f"utilitarian:{block_name}",
                                },
                                {
                                    "type": "minecraft:item",
                                    "condition": {"type": "minecraft:survives_explosion"},
                                    "name": fallback_item,
                                },
                            ],
                        }
                    ],
                }
            ],
            "random_sequence": f"utilitarian:blocks/{block_name}",
        },
    )


def shaped(name: str, pattern: list[str], key: dict[str, str], result_id: str, count: int = 1) -> None:
    cc.write_json(
        DATA_UTIL / "recipe" / f"{name}.json",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": pattern,
            "key": {k: v for k, v in key.items()},
            "result": {"id": result_id, "count": count},
        },
    )


def shapeless(name: str, ingredients: list[str], result_id: str, count: int = 1) -> None:
    cc.write_json(
        DATA_UTIL / "recipe" / f"{name}.json",
        {
            "type": "minecraft:crafting_shapeless",
            "ingredients": ingredients,
            "result": {"id": result_id, "count": count},
        },
    )


def build_recipes() -> int:
    count = 0
    # Tiny fuel conversions
    shapeless("tiny_coal", ["minecraft:coal"], "utilitarian:tiny_coal", 8)
    shapeless("coal_from_tiny", ["utilitarian:tiny_coal"] * 8, "minecraft:coal", 1)
    shapeless("tiny_charcoal", ["minecraft:charcoal"], "utilitarian:tiny_charcoal", 8)
    shapeless("charcoal_from_tiny", ["utilitarian:tiny_charcoal"] * 8, "minecraft:charcoal", 1)
    count += 4

    # Snad & soil blocks (matches upstream recipes)
    shapeless("snad", ["minecraft:sand", "minecraft:sand"], "utilitarian:snad", 1)
    shapeless("red_snad", ["minecraft:red_sand", "minecraft:red_sand"], "utilitarian:red_snad", 1)
    shapeless("soul_snad", ["minecraft:soul_sand", "minecraft:soul_sand"], "utilitarian:soul_snad", 1)
    shaped("drit", ["DDD", "DBD", "DDD"], {"D": "minecraft:dirt", "B": "minecraft:bone"}, "utilitarian:drit", 1)
    count += 4

    # Utility blocks (matches upstream ATM10A recipes with Horizon string item IDs)
    shaped(
        "angel_block",
        [" F ", "GOG", " F "],
        {"F": "minecraft:feather", "O": "minecraft:obsidian", "G": "minecraft:gold_ingot"},
        "utilitarian:angel_block",
    )
    shaped(
        "angel_block_rot",
        [" G ", "FOF", " G "],
        {"F": "minecraft:feather", "O": "minecraft:obsidian", "G": "minecraft:gold_ingot"},
        "utilitarian:angel_block",
    )
    shaped(
        "lapis_lamp",
        [" L ", "LRL", " L "],
        {"L": "minecraft:lapis_lazuli", "R": "minecraft:redstone_lamp"},
        "utilitarian:lapis_lamp",
    )
    shapeless("inverted_lapis_lamp", ["utilitarian:lapis_lamp", "minecraft:lever"], "utilitarian:inverted_lapis_lamp")
    shapeless("inverted_redstone_lamp", ["minecraft:redstone_lamp", "minecraft:lever"], "utilitarian:inverted_redstone_lamp")
    shapeless("sound_muffler", ["#minecraft:wool", "minecraft:note_block"], "utilitarian:sound_muffler")
    shaped(
        "fluid_hopper",
        ["IWI", "IBI", " I "],
        {"I": "minecraft:iron_ingot", "W": "minecraft:white_dye", "B": "minecraft:bucket"},
        "utilitarian:fluid_hopper",
    )
    shaped(
        "redstone_clock",
        [" R ", "RCR", " R "],
        {"C": "minecraft:chiseled_stone_bricks", "R": "minecraft:redstone"},
        "utilitarian:redstone_clock",
    )
    shaped(
        "well_behaved_dropper",
        [" G ", "GDG", " G "],
        {"G": "minecraft:gold_nugget", "D": "minecraft:dropper"},
        "utilitarian:well_behaved_dropper",
    )
    shaped(
        "magnet",
        ["CIC"],
        {"C": "minecraft:copper_ingot", "I": "minecraft:iron_block"},
        "utilitarian:magnet",
    )
    shaped(
        "tps_meter",
        [" C ", "COC", " C "],
        {"C": "minecraft:comparator", "O": "minecraft:obsidian"},
        "utilitarian:tps_meter",
    )
    count += 11

    # Utility items (matches upstream ATM10A recipes)
    shaped(
        "trowel",
        ["S  ", " II"],
        {"S": "minecraft:stick", "I": "minecraft:iron_ingot"},
        "utilitarian:trowel",
    )
    shapeless("unname_tag", ["minecraft:name_tag", "minecraft:white_dye"], "utilitarian:unname_tag")
    shapeless("restraining_order", ["minecraft:paper", "minecraft:lead"], "utilitarian:restraining_order")
    shaped(
        "no_soliciting_banner",
        ["WWW", "WLW", " S "],
        {"W": "#minecraft:wool", "L": "minecraft:lead", "S": "minecraft:stick"},
        "utilitarian:no_soliciting_banner",
    )
    shaped(
        "no_raider_block",
        [" C ", "WBW", " W "],
        {"C": "minecraft:crossbow", "W": "minecraft:white_wool", "B": "minecraft:white_banner"},
        "utilitarian:no_raider_block",
    )
    count += 5

    # Soliciting & trapped soliciting carpets (matches upstream: #minecraft:small_flowers + tripwire_hook)
    for color in DYE_COLORS:
        shapeless(
            f"{color}_soliciting_carpet",
            [f"minecraft:{color}_carpet", "#minecraft:small_flowers"],
            f"utilitarian:{color}_soliciting_carpet",
        )
        shapeless(
            f"{color}_trapped_soliciting_carpet",
            [f"utilitarian:{color}_soliciting_carpet", "minecraft:tripwire_hook"],
            f"utilitarian:{color}_trapped_soliciting_carpet",
        )
        count += 2

    return count


def build_tags() -> None:
    trapped = [f"utilitarian:{c}_trapped_soliciting_carpet" for c in DYE_COLORS]
    cc.write_json(DATA_UTIL / "tags" / "block" / "trapped_soliciting_carpets.json", {"values": trapped})
    cc.write_json(DATA_UTIL / "tags" / "block" / "mufflers.json", {"values": ["utilitarian:sound_muffler"]})
    cc.write_json(
        DATA_UTIL / "tags" / "block" / "magnet_valid_blocks.json",
        {"values": ["#minecraft:anvil", "minecraft:iron_block"]},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "block" / "farmland_cansurvive.json",
        {"values": ["minecraft:pumpkin", "minecraft:melon"]},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "entity_type" / "traders.json",
        {"values": ["minecraft:wandering_trader", "minecraft:trader_llama"]},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "entity_type" / "raiders.json",
        {"values": ["minecraft:pillager", "minecraft:vindicator", "minecraft:evoker", "minecraft:ravager", "minecraft:witch"]},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "entity_type" / "trampling_entities.json",
        {"values": []},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "entity_type" / "cursed_grrass_blacklist.json",
        {"values": []},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "item" / "trowel_blacklist.json",
        {"values": []},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "item" / "hoe_planting_blacklist.json",
        {"values": []},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "item" / "nitwit_convert.json",
        {"values": ["minecraft:bookshelf"]},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "item" / "equipment_despawn_blacklist.json",
        {
            "values": [
                "minecraft:leather_helmet",
                "minecraft:leather_chestplate",
                "minecraft:leather_leggings",
                "minecraft:leather_boots",
                "minecraft:stone_sword",
                "minecraft:fishing_rod",
                "minecraft:iron_sword",
                "minecraft:iron_shovel",
                "minecraft:iron_axe",
                "minecraft:golden_helmet",
                "minecraft:golden_chestplate",
                "minecraft:golden_leggings",
                "minecraft:golden_boots",
                "minecraft:golden_axe",
                "minecraft:golden_sword",
                "minecraft:crossbow",
                "minecraft:shield",
                "minecraft:bow",
            ]
        },
    )

    # Vanilla tags (NOTE: foreign compat namespaces like actuallyadditions/curios intentionally omitted)
    cc.write_json(
        DATA_MC / "tags" / "block" / "supports_nether_wart.json",
        {"replace": False, "values": ["utilitarian:soul_snad"]},
    )
    cc.write_json(
        DATA_MC / "tags" / "block" / "sand.json",
        {"replace": False, "values": ["utilitarian:snad", "utilitarian:red_snad"]},
    )
    cc.write_json(
        DATA_MC / "tags" / "block" / "mineable" / "shovel.json",
        {"replace": False, "values": ["utilitarian:snad", "utilitarian:red_snad", "utilitarian:soul_snad", "utilitarian:drit", "utilitarian:grrass", "utilitarian:cursed_grrass"]},
    )
    cc.write_json(
        DATA_MC / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": ["utilitarian:angel_block", "utilitarian:lapis_lamp", "utilitarian:inverted_lapis_lamp", "utilitarian:inverted_redstone_lamp", "utilitarian:fluid_hopper", "utilitarian:redstone_clock", "utilitarian:well_behaved_dropper", "utilitarian:magnet", "utilitarian:tps_meter"]},
    )
    cc.write_json(
        DATA_MC / "tags" / "block" / "mineable" / "axe.json",
        {"replace": False, "values": ["utilitarian:no_soliciting_banner", "utilitarian:no_soliciting_wall_banner"]},
    )
    cc.write_json(
        DATA_MC / "tags" / "block" / "banners.json",
        {"replace": False, "values": ["utilitarian:no_soliciting_banner", "utilitarian:no_soliciting_wall_banner"]},
    )
    cc.write_json(
        DATA_MC / "tags" / "item" / "banners.json",
        {"replace": False, "values": ["utilitarian:no_soliciting_banner"]},
    )
    # Mark custom damage types optional so Horizon 0342a42 doesn't error during vanilla damage-tag load.
    opt_damage = [
        {"id": "utilitarian:drit", "required": False},
        {"id": "utilitarian:grrass", "required": False},
    ]
    cc.write_json(
        DATA_MC / "tags" / "damage_type" / "bypasses_armor.json",
        {"replace": False, "values": opt_damage},
    )
    cc.write_json(
        DATA_MC / "tags" / "damage_type" / "bypasses_resistance.json",
        {"replace": False, "values": opt_damage},
    )
    cc.write_json(
        DATA_MC / "tags" / "damage_type" / "bypasses_shield.json",
        {"replace": False, "values": opt_damage},
    )


def build_damage_types() -> None:
    cc.write_json(
        DATA_UTIL / "damage_type" / "drit.json",
        {
            "exhaustion": 0.0,
            "effects": "poking",
            "message_id": "utilitarian.drit",
            "scaling": "when_caused_by_living_non_player",
        },
    )
    cc.write_json(
        DATA_UTIL / "damage_type" / "grrass.json",
        {
            "exhaustion": 0.1,
            "message_id": "utilitarian.grrass",
            "scaling": "when_caused_by_living_non_player",
        },
    )


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest:
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
        print("[ARR] Staged client-only [[jar]] asset layer via use-jar")
    else:
        print("[ARR] [[jar]] asset layer already declared in horizon-mod.toml")


def main() -> None:
    # 1. Core blocks + item definitions
    tab_items: list[str] = []
    block_count = 0
    for name, spec in CORE_BLOCK_DEFS.items():
        cc.write_json(DATA_UTIL / "horizon" / "block" / f"{name}.json", spec)
        has_item = spec.get("item", True)
        if name == "no_soliciting_wall_banner":
            write_block_loot_table(name, "utilitarian:no_soliciting_banner")
        elif name in ("grrass", "cursed_grrass"):
            write_silk_touch_loot_table(name, "utilitarian:drit")
        else:
            write_block_loot_table(name)
        if has_item:
            cc.write_item_definition(MOD_DIR, "utilitarian", name, f"utilitarian:item/{name}")
            tab_items.append(f"utilitarian:{name}")
        block_count += 1

    # 2. 16 soliciting carpets + 16 trapped soliciting carpets
    for color in DYE_COLORS:
        for trapped in (False, True):
            name = f"{color}_trapped_soliciting_carpet" if trapped else f"{color}_soliciting_carpet"
            cc.write_json(
                DATA_UTIL / "horizon" / "block" / f"{name}.json",
                {
                    "template": f"minecraft:{color}_carpet",
                    "properties": {"hardness": 0.1, "explosion_resistance": 0.1, "sounds": "minecraft:white_wool", "occludes": False},
                },
            )
            write_block_loot_table(name)
            cc.write_item_definition(MOD_DIR, "utilitarian", name, f"utilitarian:item/{name}")
            tab_items.append(f"utilitarian:{name}")
            block_count += 1

    # 3. Non-block items + 26.4.1 item model pointers
    item_count = 0
    for name, spec in ITEM_DEFS.items():
        cc.write_json(DATA_UTIL / "horizon" / "item" / f"{name}.json", spec)
        cc.write_item_definition(MOD_DIR, "utilitarian", name, f"utilitarian:item/{name}")
        tab_items.append(f"utilitarian:{name}")
        item_count += 1

    # 4. Creative tab
    cc.write_json(
        DATA_UTIL / "horizon" / "creative_tab" / "utilitarian.json",
        {
            "title": "Utilitarian",
            "icon": "utilitarian:trowel",
            "items": tab_items,
        },
    )

    # 5. Damage types, recipes, tags
    build_damage_types()
    recipe_count = build_recipes()
    build_tags()

    # 5b. Clean-room bare-parent redirect models (absent from upstream jar; fixes bare
    # `"parent": "block/block"` in magnet.json and `"block/thin_block"` in soliciting_carpet.json).
    cc.write_json(
        MOD_DIR / "assets" / "utilitarian" / "models" / "block" / "block.json",
        {"parent": "minecraft:block/block"},
    )
    cc.write_json(
        MOD_DIR / "assets" / "utilitarian" / "models" / "block" / "thin_block.json",
        {"parent": "minecraft:block/thin_block"},
    )

    # 6. Ensure client-only [[jar]] asset layer (zero ARR bytes copied into mod/assets/)
    ensure_use_jar()

    print(f"[ARR clean-room] blocks={block_count} items={item_count} recipes={recipe_count}")


if __name__ == "__main__":
    main()
