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
DATA_AA = MOD_DIR / "data" / "actuallyadditions"
DATA_CURIOS = MOD_DIR / "data" / "curios"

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
    cc.write_json(
        DATA_UTIL / "loot_table" / "blocks" / f"{block_name}.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "bonus_rolls": 0.0,
                    "rolls": 1.0,
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "conditions": [{"condition": "minecraft:survives_explosion"}],
                            "name": drop_item or f"utilitarian:{block_name}",
                        }
                    ],
                }
            ],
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

    # Snad & soil blocks
    shapeless("snad", ["minecraft:sand", "minecraft:sand"], "utilitarian:snad", 1)
    shapeless("red_snad", ["minecraft:red_sand", "minecraft:red_sand"], "utilitarian:red_snad", 1)
    shapeless("soul_snad", ["minecraft:soul_sand", "minecraft:soul_sand"], "utilitarian:soul_snad", 1)
    shaped("drit", ["DD", "DD"], {"D": "minecraft:dirt"}, "utilitarian:drit", 4)
    count += 4

    # Utility blocks
    shaped(
        "angel_block",
        [" F ", "FOF", " G "],
        {"F": "minecraft:feather", "O": "minecraft:obsidian", "G": "minecraft:gold_ingot"},
        "utilitarian:angel_block",
    )
    shaped(
        "lapis_lamp",
        [" L ", "LGL", " L "],
        {"L": "minecraft:lapis_lazuli", "G": "minecraft:glowstone"},
        "utilitarian:lapis_lamp",
    )
    shapeless("inverted_lapis_lamp", ["utilitarian:lapis_lamp", "minecraft:redstone_torch"], "utilitarian:inverted_lapis_lamp")
    shapeless("inverted_redstone_lamp", ["minecraft:redstone_lamp", "minecraft:redstone_torch"], "utilitarian:inverted_redstone_lamp")
    shapeless("sound_muffler", ["minecraft:white_wool", "minecraft:note_block"], "utilitarian:sound_muffler")
    shaped(
        "fluid_hopper",
        ["I I", "IBI", " I "],
        {"I": "minecraft:iron_ingot", "B": "minecraft:bucket"},
        "utilitarian:fluid_hopper",
    )
    shaped(
        "redstone_clock",
        ["SRS", "RTR", "SRS"],
        {"S": "minecraft:stone", "R": "minecraft:redstone", "T": "minecraft:redstone_torch"},
        "utilitarian:redstone_clock",
    )
    shaped(
        "well_behaved_dropper",
        ["CCC", "CDC", "C C"],
        {"C": "minecraft:cobblestone", "D": "minecraft:dropper"},
        "utilitarian:well_behaved_dropper",
    )
    shaped(
        "magnet",
        ["I I", "IRI", "LLL"],
        {"I": "minecraft:iron_ingot", "R": "minecraft:redstone_block", "L": "minecraft:lapis_lazuli"},
        "utilitarian:magnet",
    )
    shaped(
        "tps_meter",
        ["IGI", "RCR", "SSS"],
        {"I": "minecraft:iron_ingot", "G": "minecraft:gold_ingot", "R": "minecraft:redstone", "C": "minecraft:clock", "S": "minecraft:stone"},
        "utilitarian:tps_meter",
    )
    count += 10

    # Utility items
    shaped(
        "trowel",
        ["  S", " I ", "I  "],
        {"S": "minecraft:stick", "I": "minecraft:iron_ingot"},
        "utilitarian:trowel",
    )
    shapeless("unname_tag", ["minecraft:name_tag", "minecraft:flint"], "utilitarian:unname_tag")
    shapeless("restraining_order", ["minecraft:paper", "minecraft:black_dye", "minecraft:feather"], "utilitarian:restraining_order")
    shaped(
        "no_soliciting_banner",
        ["WWW", "WPW", " S "],
        {"W": "minecraft:white_wool", "P": "minecraft:paper", "S": "minecraft:stick"},
        "utilitarian:no_soliciting_banner",
    )
    shaped(
        "no_raider_block",
        [" C ", "WBW", " W "],
        {"C": "minecraft:crossbow", "W": "minecraft:white_wool", "B": "minecraft:white_banner"},
        "utilitarian:no_raider_block",
    )
    count += 5

    # Soliciting & trapped soliciting carpets
    for color in DYE_COLORS:
        shapeless(
            f"{color}_soliciting_carpet",
            [f"minecraft:{color}_carpet", "minecraft:emerald"],
            f"utilitarian:{color}_soliciting_carpet",
        )
        shapeless(
            f"{color}_trapped_soliciting_carpet",
            [f"utilitarian:{color}_soliciting_carpet", "minecraft:iron_sword"],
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
        {"values": ["minecraft:sand", "minecraft:red_sand", "minecraft:gravel", "minecraft:anvil", "utilitarian:snad", "utilitarian:red_snad"]},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "block" / "farmland_cansurvive.json",
        {"values": ["minecraft:wheat", "minecraft:carrots", "minecraft:potatoes", "minecraft:beetroots"]},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "entity_type" / "traders.json",
        {"values": ["minecraft:wandering_trader"]},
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
        {"values": ["minecraft:wither", "minecraft:ender_dragon", "minecraft:elder_guardian", "minecraft:warden"]},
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
        {"values": ["minecraft:book"]},
    )
    cc.write_json(
        DATA_UTIL / "tags" / "item" / "equipment_despawn_blacklist.json",
        {"values": []},
    )

    # Compat tags in declared namespaces (tiny coals, curios)
    cc.write_json(
        DATA_AA / "tags" / "item" / "tiny_coals.json",
        {"values": ["utilitarian:tiny_coal", "utilitarian:tiny_charcoal"]},
    )
    cc.write_json(
        DATA_CURIOS / "tags" / "item" / "curio.json",
        {"values": ["utilitarian:restraining_order"]},
    )

    # Vanilla tags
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
    cc.write_json(
        DATA_MC / "tags" / "damage_type" / "bypasses_armor.json",
        {"replace": False, "values": ["utilitarian:drit", "utilitarian:grrass"]},
    )
    cc.write_json(
        DATA_MC / "tags" / "damage_type" / "bypasses_resistance.json",
        {"replace": False, "values": ["utilitarian:drit", "utilitarian:grrass"]},
    )
    cc.write_json(
        DATA_MC / "tags" / "damage_type" / "bypasses_shield.json",
        {"replace": False, "values": ["utilitarian:drit", "utilitarian:grrass"]},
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

    # 6. Ensure client-only [[jar]] asset layer (zero ARR bytes copied into mod/assets/)
    ensure_use_jar()

    print(f"[ARR clean-room] blocks={block_count} items={item_count} recipes={recipe_count}")


if __name__ == "__main__":
    main()
