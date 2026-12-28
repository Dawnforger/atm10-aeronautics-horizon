#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data/ for Allthemodium (`allthemodium`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, blockstates, or lang files into
  mod/assets/ or the .hmod package.
- Wires the player's verified local jar as a client-only [[jar]] passive layer
  (`take = ["assets/allthemodium"]`) via `cargo-horizon-mod horizon-mod use-jar`.
- Emits clean-room Horizon 26.4.1 declarations (blocks, items, fluids, entity_type,
  creative_tab), recipes, loot tables, and tags matching ATM10A Allthemodium 3.2.1.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/allthemodium-3.2.1_mc_1.21.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data" / "allthemodium"
MC_TAGS_DIR = MOD_DIR / "data" / "minecraft" / "tags"

NS = "allthemodium"

# Exact armor stats from ArmorRegistries.java
ARMOR_TIERS = {
    "allthemodium": {
        "helmet": 4,
        "chestplate": 9,
        "leggings": 7,
        "boots": 4,
        "toughness": 5.0,
        "knockback_resistance": 0.5,
    },
    "vibranium": {
        "helmet": 6,
        "chestplate": 11,
        "leggings": 9,
        "boots": 6,
        "toughness": 9.0,
        "knockback_resistance": 0.8,
    },
    "unobtainium": {
        "helmet": 8,
        "chestplate": 13,
        "leggings": 11,
        "boots": 8,
        "toughness": 15.0,
        "knockback_resistance": 1.0,
    },
}

# Exact tool stats from ATMTier.java
TOOL_TIERS = {
    "allthemodium": {"speed": 15.0, "attack_bonus": 12.0, "uses": 9001},
    "vibranium": {"speed": 16.0, "attack_bonus": 25.0, "uses": 9001},
    "unobtainium": {"speed": 18.0, "attack_bonus": 35.0, "uses": 9001},
    "alloy": {"speed": 35.0, "attack_bonus": 65.0, "uses": 9001},
}

EQUIP_SLOTS = {
    "helmet": "head",
    "chestplate": "chest",
    "leggings": "legs",
    "boots": "feet",
}

TEMPLATE_ARMOR = {
    "helmet": "minecraft:netherite_helmet",
    "chestplate": "minecraft:netherite_chestplate",
    "leggings": "minecraft:netherite_leggings",
    "boots": "minecraft:netherite_boots",
}

# Exact food stats from ModFoods.java
FOODS = {
    "allthemodium_apple": {"template": "minecraft:golden_apple", "nutrition": 20, "saturation": 2.0},
    "allthemodium_carrot": {"template": "minecraft:golden_carrot", "nutrition": 40, "saturation": 4.0},
    "ancient_soulberries": {"template": "minecraft:sweet_berries", "nutrition": 5, "saturation": 4.0},
}


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_block(block_id: str, spec: dict) -> None:
    cc.write_json(DATA_DIR / "horizon" / "block" / f"{block_id}.json", spec)


def write_item(item_id: str, spec: dict) -> None:
    cc.write_json(DATA_DIR / "horizon" / "item" / f"{item_id}.json", spec)


def write_fluid(fluid_id: str, spec: dict) -> None:
    cc.write_json(DATA_DIR / "horizon" / "fluid" / f"{fluid_id}.json", spec)


def write_recipe(rel_path: str, recipe: dict) -> None:
    cc.write_json(DATA_DIR / "recipe" / f"{rel_path}.json", recipe)


def write_loot(rel_path: str, table: dict) -> None:
    cc.write_json(DATA_DIR / "loot_table" / f"{rel_path}.json", table)


def write_tag(base: Path, rel_path: str, values: list[str], replace: bool = False) -> None:
    cc.write_json(base / f"{rel_path}.json", {"replace": replace, "values": values})


def drop_self_loot(block_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [{"type": "minecraft:item", "name": f"{NS}:{block_id}"}],
            }
        ],
    }


def drop_item_loot(item_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [{"type": "minecraft:item", "name": item_id}],
            }
        ],
    }


def build_blocks() -> tuple[list[str], list[str], list[str]]:
    """Generate clean-room Horizon block declarations.

    Returns (all_block_items, pickaxe_blocks, axe_blocks).
    """
    block_items: list[str] = []
    pickaxe: list[str] = []
    axe: list[str] = []

    def add_block(bid: str, spec: dict, mine: str | None = None, loot: dict | None = None) -> None:
        write_block(bid, spec)
        if spec.get("item", True):
            block_items.append(f"{NS}:{bid}")
        if mine == "pickaxe":
            pickaxe.append(f"{NS}:{bid}")
        elif mine == "axe":
            axe.append(f"{NS}:{bid}")
        if loot is not None:
            write_loot(f"blocks/{bid}", loot)
        elif spec.get("item", True):
            write_loot(f"blocks/{bid}", drop_self_loot(bid))

    # Ores: player-mineable only (high blast resistance + immovable + requires_tool)
    ores = [
        ("allthemodium_ore", "minecraft:iron_ore", 15, 1500.0, f"{NS}:raw_allthemodium"),
        ("allthemodium_slate_ore", "minecraft:deepslate_iron_ore", 15, 1500.0, f"{NS}:raw_allthemodium"),
        ("vibranium_ore", "minecraft:nether_gold_ore", 0, 2500.0, f"{NS}:raw_vibranium"),
        ("other_vibranium_ore", "minecraft:nether_gold_ore", 0, 2500.0, f"{NS}:raw_vibranium"),
        ("unobtainium_ore", "minecraft:ancient_debris", 0, 5000.0, f"{NS}:raw_unobtainium"),
    ]
    for bid, tpl, light, res, raw_drop in ores:
        props = {
            "hardness": 12.0,
            "explosion_resistance": res,
            "sounds": "minecraft:stone",
            "requires_tool": True,
            "push_reaction": "IMMOVEABLE",
        }
        if light > 0:
            props["light"] = light
        add_block(
            bid,
            {
                "template": tpl,
                "properties": props,
                "item": True,
            },
            mine="pickaxe",
            loot=drop_item_loot(raw_drop),
        )

    # Storage / raw / alloy / heart blocks
    metals = [
        "allthemodium_block",
        "vibranium_block",
        "unobtainium_block",
        "raw_allthemodium_block",
        "raw_vibranium_block",
        "raw_unobtainium_block",
        "vibranium_allthemodium_alloy_block",
        "unobtainium_allthemodium_alloy_block",
        "unobtainium_vibranium_alloy_block",
        "piglich_heart_block",
    ]
    for bid in metals:
        add_block(
            bid,
            {
                "template": "minecraft:iron_block",
                "properties": {
                    "hardness": 7.0,
                    "explosion_resistance": 1200.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            mine="pickaxe",
        )

    # Teleport Pad: thin 16x3x16 block with `spawned` boolean state property
    add_block(
        "teleport_pad",
        {
            "template": "minecraft:obsidian",
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 3600.0,
                "light": 4,
                "sounds": "minecraft:obsidian",
                "occludes": False,
                "push_reaction": "IMMOVEABLE",
            },
            "state_properties": {"spawned": {"type": "boolean"}},
            "default_state": {"spawned": "false"},
            "shapes": {"default": [[0.0, 0.0, 0.0, 16.0, 3.0, 16.0]]},
            "collision_shapes": {"default": [[0.0, 0.0, 0.0, 16.0, 3.0, 16.0]]},
            "item": True,
        },
        mine="pickaxe",
        loot={
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {
                        "type": "minecraft:match_block",
                        "blocks": f"{NS}:teleport_pad",
                        "state": {"spawned": "false"},
                    },
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:teleport_pad"}],
                }
            ],
        },
    )

    # Suspicious blocks
    add_block(
        "suspicious_clay",
        {
            "template": "minecraft:suspicious_sand",
            "properties": {"hardness": 0.6, "sounds": "minecraft:clay"},
            "item": True,
        },
    )
    add_block(
        "suspicious_soul_sand",
        {
            "template": "minecraft:suspicious_sand",
            "properties": {"hardness": 0.5, "sounds": "minecraft:soul_sand"},
            "item": True,
        },
    )

    # Ancient soils
    add_block(
        "ancient_dirt",
        {"template": "minecraft:dirt", "properties": {"hardness": 0.5, "sounds": "minecraft:dirt"}, "item": True},
    )
    add_block(
        "ancient_podzol",
        {"template": "minecraft:podzol", "properties": {"hardness": 0.5, "sounds": "minecraft:dirt"}, "item": True},
    )
    add_block(
        "ancient_grass",
        {
            "template": "minecraft:grass_block",
            "properties": {"hardness": 0.6, "sounds": "minecraft:grass_block"},
            "item": True,
        },
    )

    # Ancient stone sets (full + slab + stairs + wall)
    stone_bases = [
        "ancient_stone",
        "ancient_smooth_stone",
        "ancient_polished_stone",
        "ancient_mossy_stone",
        "ancient_stone_bricks",
        "ancient_chiseled_stone_bricks",
        "ancient_cracked_stone_bricks",
    ]
    for base in stone_bases:
        add_block(
            base,
            {
                "template": "minecraft:stone_bricks",
                "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone"},
                "item": True,
            },
            mine="pickaxe",
        )
        slab_base = base[:-1] if base.endswith("s") else base
        slab_id = f"{slab_base}_slabs" if base != "ancient_stone_bricks" else "ancient_stone_brick_slabs"
        stair_id = f"{slab_base}_stairs" if base != "ancient_stone_bricks" else "ancient_stone_brick_stairs"
        wall_id = f"{slab_base}_wall" if base != "ancient_stone_bricks" else "ancient_stone_brick_wall"
        if base == "ancient_chiseled_stone_bricks":
            slab_id = "ancient_chiseled_stone_brick_slabs"
            stair_id = "ancient_chiseled_stone_brick_stairs"
            wall_id = "ancient_chiseled_stone_brick_wall"
        elif base == "ancient_cracked_stone_bricks":
            slab_id = "ancient_cracked_stone_brick_slabs"
            stair_id = "ancient_cracked_stone_brick_stairs"
            wall_id = "ancient_cracked_stone_brick_wall"
        add_block(
            slab_id,
            {
                "template": "minecraft:stone_brick_slab",
                "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone"},
                "item": True,
            },
            mine="pickaxe",
        )
        add_block(
            stair_id,
            {
                "template": "minecraft:stone_brick_stairs",
                "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone"},
                "item": True,
            },
            mine="pickaxe",
        )
        add_block(
            wall_id,
            {
                "template": "minecraft:stone_brick_wall",
                "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone"},
                "item": True,
            },
            mine="pickaxe",
        )

    # Wood sets: ancient, demonic, soul
    logs = [
        "ancient_log_0",
        "ancient_log_1",
        "ancient_log_2",
        "stripped_ancient_log",
        "demonic_log",
        "stripped_demonic_log",
        "soul_log",
        "soul_log_0",
        "soul_log_1",
        "soul_log_2",
        "stripped_soul_log",
    ]
    for log_id in logs:
        add_block(
            log_id,
            {
                "template": "minecraft:oak_log",
                "properties": {"hardness": 2.0, "sounds": "minecraft:oak_log"},
                "item": True,
            },
            mine="axe",
        )

    for wood in ("ancient", "demonic", "soul"):
        add_block(
            f"{wood}_planks",
            {"template": "minecraft:oak_planks", "properties": {"hardness": 2.0, "sounds": "minecraft:oak_planks"}, "item": True},
            mine="axe",
        )
        add_block(
            f"{wood}_wooden_slabs",
            {"template": "minecraft:oak_slab", "properties": {"hardness": 2.0, "sounds": "minecraft:oak_planks"}, "item": True},
            mine="axe",
        )
        add_block(
            f"{wood}_wooden_stairs",
            {"template": "minecraft:oak_stairs", "properties": {"hardness": 2.0, "sounds": "minecraft:oak_planks"}, "item": True},
            mine="axe",
        )
        add_block(
            f"{wood}_wooden_fence",
            {"template": "minecraft:oak_fence", "properties": {"hardness": 2.0, "sounds": "minecraft:oak_planks"}, "item": True},
            mine="axe",
        )
        add_block(
            f"{wood}_wooden_fence_gate",
            {"template": "minecraft:oak_fence_gate", "properties": {"hardness": 2.0, "sounds": "minecraft:oak_planks"}, "item": True},
            mine="axe",
        )
        add_block(
            f"{wood}_door",
            {"template": "minecraft:oak_door", "properties": {"hardness": 3.0, "sounds": "minecraft:oak_planks"}, "item": True},
            mine="axe",
        )
        add_block(
            f"{wood}_trap_door",
            {"template": "minecraft:oak_trapdoor", "properties": {"hardness": 3.0, "sounds": "minecraft:oak_planks"}, "item": True},
            mine="axe",
        )
        add_block(
            f"{wood}_bookshelf",
            {"template": "minecraft:bookshelf", "properties": {"hardness": 1.5, "sounds": "minecraft:oak_planks"}, "item": True},
            mine="axe",
        )
        add_block(
            f"{wood}_leaves",
            {"template": "minecraft:oak_leaves", "properties": {"hardness": 0.2, "sounds": "minecraft:oak_leaves"}, "item": True},
        )
        add_block(
            f"{wood}_leaves_bottom",
            {"template": "minecraft:oak_leaves", "properties": {"hardness": 0.2, "sounds": "minecraft:oak_leaves"}, "item": True},
        )
        add_block(
            f"{wood}_sapling",
            {"template": "minecraft:oak_sapling", "properties": {"hardness": 0.0, "sounds": "minecraft:grass_block"}, "item": True},
        )
        add_block(
            f"{wood}_herb",
            {"template": "minecraft:short_grass", "properties": {"hardness": 0.0, "sounds": "minecraft:grass_block"}, "item": True},
        )

    add_block(
        "ancient_fern",
        {"template": "minecraft:fern", "properties": {"hardness": 0.0, "sounds": "minecraft:grass_block"}, "item": True},
    )
    add_block(
        "ancient_cavevines",
        {
            "template": "minecraft:cave_vines",
            "growing_plant": {
                "head": f"{NS}:ancient_cavevines",
                "body": f"{NS}:ancient_cavevines_plant",
                "direction": "down",
            },
            "properties": {"hardness": 0.0, "sounds": "minecraft:grass_block", "light": 10},
            "item": False,
        },
    )
    add_block(
        "ancient_cavevines_plant",
        {
            "template": "minecraft:cave_vines_plant",
            "properties": {"hardness": 0.0, "sounds": "minecraft:grass_block", "light": 10},
            "item": False,
        },
    )

    return block_items, pickaxe, axe


def build_fluids() -> list[str]:
    """Generate Horizon 26.4.1 fluid declarations (world + bucket item)."""
    fluids = [
        ("soul_lava", "minecraft:block/lava_still", 0xFF33B5E5, 10, 1, 2),
        ("molten_allthemodium", "minecraft:block/lava_still", 0xFFF2C94C, 15, 2, 2),
        ("molten_vibranium", "minecraft:block/lava_still", 0xFF27AE60, 15, 2, 2),
        ("molten_unobtainium", "minecraft:block/lava_still", 0xFF9B51E0, 15, 2, 2),
    ]
    buckets: list[str] = []
    for fid, sprite, tint, tick_delay, drop_off, slope in fluids:
        write_fluid(
            fid,
            {
                "sprite": sprite,
                "tint": tint,
                "world": {
                    "tick_delay": tick_delay,
                    "drop_off": drop_off,
                    "slope_find_distance": slope,
                    "source_conversion": False,
                    "bucket": True,
                },
            },
        )
        buckets.append(f"{NS}:{fid}_bucket")
    return buckets


def build_items() -> list[str]:
    """Generate clean-room Horizon item declarations matching ATM10A Allthemodium 3.2.1."""
    items: list[str] = []

    def add_item(iid: str, spec: dict) -> None:
        write_item(iid, spec)
        items.append(f"{NS}:{iid}")

    # Material items for all 3 ore tiers
    material_suffixes = [
        ("raw_{t}", "minecraft:raw_gold"),
        ("{t}_ingot", "minecraft:gold_ingot"),
        ("{t}_nugget", "minecraft:gold_nugget"),
        ("{t}_dust", "minecraft:glowstone_dust"),
        ("dirty_{t}_dust", "minecraft:redstone"),
        ("{t}_clump", "minecraft:raw_iron"),
        ("{t}_crystal", "minecraft:amethyst_shard"),
        ("{t}_shard", "minecraft:prismarine_shard"),
        ("crushed_{t}", "minecraft:raw_gold"),
        ("{t}_gear", "minecraft:iron_ingot"),
        ("{t}_plate", "minecraft:iron_ingot"),
        ("{t}_rod", "minecraft:blaze_rod"),
        ("{t}_upgrade_smithing_template", "minecraft:netherite_upgrade_smithing_template"),
        ("vapor_{t}_bucket", "minecraft:bucket"),
    ]
    for tier in ("allthemodium", "vibranium", "unobtainium"):
        for pat, tpl in material_suffixes:
            iid = pat.format(t=tier)
            spec: dict = {"template": tpl}
            if iid.endswith("_ingot") or iid.endswith("_smithing_template"):
                spec["rarity"] = "rare" if tier == "allthemodium" else "epic"
                spec["components"] = {"minecraft:damage_resistant": {"types": "#minecraft:is_fire"}}
            add_item(iid, spec)

    # Alloy ingots and dusts
    for alloy in (
        "vibranium_allthemodium_alloy",
        "unobtainium_allthemodium_alloy",
        "unobtainium_vibranium_alloy",
    ):
        add_item(
            f"{alloy}_ingot",
            {
                "template": "minecraft:netherite_ingot",
                "rarity": "epic",
                "components": {"minecraft:damage_resistant": {"types": "#minecraft:is_fire"}},
            },
        )
        add_item(f"{alloy}_dust", {"template": "minecraft:glowstone_dust", "rarity": "epic"})

    # Boss drop
    add_item(
        "piglich_heart",
        {
            "template": "minecraft:heart_of_the_sea",
            "rarity": "epic",
            "components": {"minecraft:damage_resistant": {"types": "#minecraft:is_fire"}},
        },
    )

    # Armor pieces (exact defense, toughness, knockback resistance, unbreakable)
    for tier, stats in ARMOR_TIERS.items():
        for piece, equip_slot in EQUIP_SLOTS.items():
            iid = f"{tier}_{piece}"
            add_item(
                iid,
                {
                    "template": TEMPLATE_ARMOR[piece],
                    "rarity": "epic",
                    "components": {
                        "minecraft:unbreakable": {},
                        "minecraft:damage_resistant": {"types": "#minecraft:is_fire"},
                        "minecraft:equippable": {"slot": equip_slot},
                        "minecraft:attribute_modifiers": [
                            {
                                "type": "minecraft:armor",
                                "id": f"{NS}:{iid}_armor",
                                "amount": float(stats[piece]),
                                "operation": "add_value",
                                "slot": equip_slot,
                            },
                            {
                                "type": "minecraft:armor_toughness",
                                "id": f"{NS}:{iid}_toughness",
                                "amount": float(stats["toughness"]),
                                "operation": "add_value",
                                "slot": equip_slot,
                            },
                            {
                                "type": "minecraft:knockback_resistance",
                                "id": f"{NS}:{iid}_kb_res",
                                "amount": float(stats["knockback_resistance"]),
                                "operation": "add_value",
                                "slot": equip_slot,
                            },
                        ],
                    },
                },
            )

    # Tools and weapons (exact ATMTier attack bonus & speed, unbreakable)
    def tool_item(iid: str, template: str, dmg_offset: float, speed_val: float) -> None:
        add_item(
            iid,
            {
                "template": template,
                "rarity": "epic",
                "components": {
                    "minecraft:unbreakable": {},
                    "minecraft:damage_resistant": {"types": "#minecraft:is_fire"},
                    "minecraft:attribute_modifiers": [
                        {
                            "type": "minecraft:attack_damage",
                            "id": "minecraft:base_attack_damage",
                            "amount": dmg_offset,
                            "operation": "add_value",
                            "slot": "mainhand",
                        },
                        {
                            "type": "minecraft:attack_speed",
                            "id": "minecraft:base_attack_speed",
                            "amount": speed_val,
                            "operation": "add_value",
                            "slot": "mainhand",
                        },
                    ],
                },
            },
        )

    for tier in ("allthemodium", "vibranium", "unobtainium"):
        bonus = TOOL_TIERS[tier]["attack_bonus"]
        tool_item(f"{tier}_sword", "minecraft:netherite_sword", bonus + 3.0, -2.0)
        tool_item(f"{tier}_pickaxe", "minecraft:netherite_pickaxe", bonus + 1.0, -2.8)
        tool_item(f"{tier}_axe", "minecraft:netherite_axe", bonus + 5.0, -3.0)
        tool_item(f"{tier}_shovel", "minecraft:netherite_shovel", bonus + 1.5, -3.0)
        tool_item(f"{tier}_hoe", "minecraft:netherite_hoe", bonus, -0.5)
        tool_item(f"{tier}_mace", "minecraft:mace", bonus + 6.0, -3.2)
        add_item(
            f"{tier}_brush",
            {
                "template": "minecraft:brush",
                "rarity": "epic",
                "components": {
                    "minecraft:unbreakable": {},
                    "minecraft:damage_resistant": {"types": "#minecraft:is_fire"},
                },
            },
        )

    add_item(
        "allthemodium_bow",
        {
            "template": "minecraft:bow",
            "rarity": "epic",
            "components": {"minecraft:unbreakable": {}, "minecraft:damage_resistant": {"types": "#minecraft:is_fire"}},
        },
    )
    add_item(
        "vibranium_shield",
        {
            "template": "minecraft:shield",
            "rarity": "epic",
            "components": {"minecraft:unbreakable": {}, "minecraft:damage_resistant": {"types": "#minecraft:is_fire"}},
        },
    )
    add_item(
        "unobtainium_crossbow",
        {
            "template": "minecraft:crossbow",
            "rarity": "epic",
            "components": {"minecraft:unbreakable": {}, "minecraft:damage_resistant": {"types": "#minecraft:is_fire"}},
        },
    )

    alloy_bonus = TOOL_TIERS["alloy"]["attack_bonus"]
    tool_item("alloy_sword", "minecraft:netherite_sword", alloy_bonus + 4.0, -1.8)
    tool_item("alloy_pick", "minecraft:netherite_pickaxe", alloy_bonus + 2.0, -2.5)
    tool_item("alloy_axe", "minecraft:netherite_axe", alloy_bonus + 6.0, -2.8)
    tool_item("alloy_shovel", "minecraft:netherite_shovel", alloy_bonus + 2.0, -2.8)
    tool_item("alloy_paxel", "minecraft:netherite_pickaxe", alloy_bonus + 4.0, -2.4)
    tool_item("alloy_trident", "minecraft:trident", alloy_bonus + 8.0, -2.6)

    # Foods (exact ModFoods nutrition/saturation/always_edible/fast)
    for fid, fspec in FOODS.items():
        add_item(
            fid,
            {
                "template": fspec["template"],
                "rarity": "epic",
                "components": {
                    "minecraft:food": {
                        "nutrition": fspec["nutrition"],
                        "saturation": float(fspec["nutrition"] * fspec["saturation"] * 2.0),
                        "can_always_eat": True,
                    },
                    "minecraft:consumable": {"consume_seconds": 0.8},
                },
            },
        )

    return items


def build_entity_and_loot() -> None:
    cc.write_json(
        DATA_DIR / "horizon" / "entity_type" / "piglich.json",
        {
            "template": "minecraft:piglin",
            "attributes": {
                "minecraft:max_health": 9999.0,
                "minecraft:attack_damage": 12.0,
                "minecraft:armor": 24.0,
                "minecraft:armor_toughness": 24.0,
                "minecraft:movement_speed": 0.21,
            },
        },
    )
    write_loot(
        "entities/piglich",
        {
            "type": "minecraft:entity",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:piglich_heart"}],
                }
            ],
        },
    )


def build_recipes() -> None:
    """Emit clean-room Horizon 26.4.1 recipes for core Allthemodium progression."""
    # Storage blocks <-> ingots <-> nuggets
    for tier in ("allthemodium", "vibranium", "unobtainium"):
        ingot = f"{NS}:{tier}_ingot"
        nugget = f"{NS}:{tier}_nugget"
        block = f"{NS}:{tier}_block"
        raw = f"{NS}:raw_{tier}"
        raw_block = f"{NS}:raw_{tier}_block"
        dust = f"{NS}:{tier}_dust"

        write_recipe(
            f"{tier}_block_from_ingots",
            {
                "type": "minecraft:crafting_shaped",
                "pattern": ["###", "###", "###"],
                "key": {"#": ingot},
                "result": {"id": block, "count": 1},
            },
        )
        write_recipe(
            f"{tier}_ingots_from_block",
            {
                "type": "minecraft:crafting_shapeless",
                "ingredients": [block],
                "result": {"id": ingot, "count": 9},
            },
        )
        write_recipe(
            f"{tier}_ingot_from_nuggets",
            {
                "type": "minecraft:crafting_shaped",
                "pattern": ["###", "###", "###"],
                "key": {"#": nugget},
                "result": {"id": ingot, "count": 1},
            },
        )
        write_recipe(
            f"{tier}_nuggets_from_ingot",
            {
                "type": "minecraft:crafting_shapeless",
                "ingredients": [ingot],
                "result": {"id": nugget, "count": 9},
            },
        )
        write_recipe(
            f"raw_{tier}_block",
            {
                "type": "minecraft:crafting_shaped",
                "pattern": ["###", "###", "###"],
                "key": {"#": raw},
                "result": {"id": raw_block, "count": 1},
            },
        )
        write_recipe(
            f"raw_{tier}_from_block",
            {
                "type": "minecraft:crafting_shapeless",
                "ingredients": [raw_block],
                "result": {"id": raw, "count": 9},
            },
        )
        for src_name, src_item, xp in ((f"raw_{tier}", raw, 2.0), (f"{tier}_dust", dust, 1.0)):
            write_recipe(
                f"smelting/{tier}_ingot_from_{src_name}",
                {
                    "type": "minecraft:smelting",
                    "ingredient": src_item,
                    "result": {"id": ingot},
                    "experience": xp,
                    "cookingtime": 200,
                },
            )
            write_recipe(
                f"blasting/{tier}_ingot_from_{src_name}",
                {
                    "type": "minecraft:blasting",
                    "ingredient": src_item,
                    "result": {"id": ingot},
                    "experience": xp,
                    "cookingtime": 100,
                },
            )

    # Alloy blocks <-> ingots
    for alloy in (
        "vibranium_allthemodium_alloy",
        "unobtainium_allthemodium_alloy",
        "unobtainium_vibranium_alloy",
    ):
        ingot = f"{NS}:{alloy}_ingot"
        block = f"{NS}:{alloy}_block"
        dust = f"{NS}:{alloy}_dust"
        write_recipe(
            f"{alloy}_block",
            {
                "type": "minecraft:crafting_shaped",
                "pattern": ["###", "###", "###"],
                "key": {"#": ingot},
                "result": {"id": block, "count": 1},
            },
        )
        write_recipe(
            f"{alloy}_ingots_from_block",
            {
                "type": "minecraft:crafting_shapeless",
                "ingredients": [block],
                "result": {"id": ingot, "count": 9},
            },
        )
        write_recipe(
            f"smelting/{alloy}_ingot_from_dust",
            {
                "type": "minecraft:smelting",
                "ingredient": dust,
                "result": {"id": ingot},
                "experience": 4.0,
                "cookingtime": 200,
            },
        )

    # Teleport pad
    write_recipe(
        "teleport_pad",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": ["NNN", "EPE", "NNN"],
            "key": {
                "N": f"{NS}:allthemodium_nugget",
                "E": "minecraft:ender_pearl",
                "P": "minecraft:obsidian",
            },
            "result": {"id": f"{NS}:teleport_pad", "count": 1},
        },
    )

    # Piglich heart block
    write_recipe(
        "piglich_heart_block",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": ["###", "###", "###"],
            "key": {"#": f"{NS}:piglich_heart"},
            "result": {"id": f"{NS}:piglich_heart_block", "count": 1},
        },
    )

    # Foods
    write_recipe(
        "allthemodium_apple",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": [" N ", "NAN", " N "],
            "key": {"N": f"{NS}:allthemodium_nugget", "A": "minecraft:apple"},
            "result": {"id": f"{NS}:allthemodium_apple", "count": 1},
        },
    )
    write_recipe(
        "allthemodium_carrot",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": [" N ", "NCN", " N "],
            "key": {"N": f"{NS}:allthemodium_nugget", "C": "minecraft:carrot"},
            "result": {"id": f"{NS}:allthemodium_carrot", "count": 1},
        },
    )

    # Smithing upgrades: Netherite -> Allthemodium -> Vibranium -> Unobtainium
    upgrades = [
        ("netherite", "allthemodium", "minecraft"),
        ("allthemodium", "vibranium", NS),
        ("vibranium", "unobtainium", NS),
    ]
    pieces = ["helmet", "chestplate", "leggings", "boots", "sword", "pickaxe", "axe", "shovel", "hoe"]
    for src_tier, dst_tier, src_ns in upgrades:
        for piece in pieces:
            write_recipe(
                f"smithing/{dst_tier}_{piece}",
                {
                    "type": "minecraft:smithing_transform",
                    "template": f"{NS}:{dst_tier}_upgrade_smithing_template",
                    "base": f"{src_ns}:{src_tier}_{piece}",
                    "addition": f"{NS}:{dst_tier}_ingot",
                    "result": {"id": f"{NS}:{dst_tier}_{piece}"},
                },
            )

    # Planks from logs
    for wood, log_ids in (
        ("ancient", ["ancient_log_0", "ancient_log_1", "ancient_log_2", "stripped_ancient_log"]),
        ("demonic", ["demonic_log", "stripped_demonic_log"]),
        ("soul", ["soul_log", "soul_log_0", "soul_log_1", "soul_log_2", "stripped_soul_log"]),
    ):
        for log_id in log_ids:
            write_recipe(
                f"{wood}_planks_from_{log_id}",
                {
                    "type": "minecraft:crafting_shapeless",
                    "ingredients": [f"{NS}:{log_id}"],
                    "result": {"id": f"{NS}:{wood}_planks", "count": 4},
                },
            )


def build_tags(pickaxe: list[str], axe: list[str]) -> None:
    write_tag(DATA_DIR / "tags" / "block", "allthemodium_ore", [f"{NS}:allthemodium_ore", f"{NS}:allthemodium_slate_ore"])
    write_tag(DATA_DIR / "tags" / "block", "vibranium_ore", [f"{NS}:vibranium_ore", f"{NS}:other_vibranium_ore"])
    write_tag(DATA_DIR / "tags" / "block", "unobtainium_ore", [f"{NS}:unobtainium_ore"])
    write_tag(DATA_DIR / "tags" / "block", "ancient_logs", [f"{NS}:ancient_log_0", f"{NS}:ancient_log_1", f"{NS}:ancient_log_2", f"{NS}:stripped_ancient_log"])
    write_tag(DATA_DIR / "tags" / "block", "demonic_logs", [f"{NS}:demonic_log", f"{NS}:stripped_demonic_log"])
    write_tag(DATA_DIR / "tags" / "block", "soul_logs", [f"{NS}:soul_log", f"{NS}:soul_log_0", f"{NS}:soul_log_1", f"{NS}:soul_log_2", f"{NS}:stripped_soul_log"])

    for piece in ("helmet", "chestplate", "leggings", "boots"):
        write_tag(
            DATA_DIR / "tags" / "item",
            f"atm_{piece}s",
            [f"{NS}:allthemodium_{piece}", f"{NS}:vibranium_{piece}", f"{NS}:unobtainium_{piece}"],
        )

    write_tag(MC_TAGS_DIR / "block", "mineable/pickaxe", sorted(set(pickaxe)))
    write_tag(MC_TAGS_DIR / "block", "mineable/axe", sorted(set(axe)))
    write_tag(
        MC_TAGS_DIR / "block",
        "needs_diamond_tool",
        [f"{NS}:allthemodium_ore", f"{NS}:allthemodium_slate_ore"],
    )


def main() -> None:
    # 1. Wire player's local jar as client-only external layer (ARR compliance).
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/allthemodium"])

    # 2. Ensure mod/assets stays completely empty (zero upstream assets bundled).
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        for child in assets_dir.iterdir():
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    assets_dir.mkdir(parents=True, exist_ok=True)

    # 3. Clean & regenerate clean-room data/.
    clean_dir(DATA_DIR)
    clean_dir(MC_TAGS_DIR)

    block_items, pickaxe, axe = build_blocks()
    buckets = build_fluids()
    items = build_items()
    build_entity_and_loot()
    build_recipes()
    build_tags(pickaxe, axe)

    # 4. Creative tab listing all registered items & block items.
    all_tab_items = []
    seen = set()
    for iid in items + buckets + block_items:
        if iid not in seen:
            seen.add(iid)
            all_tab_items.append(iid)
    cc.write_json(
        DATA_DIR / "horizon" / "creative_tab" / "allthemodium.json",
        {
            "title": "itemGroup.allthemodium",
            "icon": f"{NS}:allthemodium_ingot",
            "items": all_tab_items,
        },
    )

    print(
        f"[ARR_USE_JAR] Generated clean-room data: "
        f"blocks={len(block_items) + 2} fluids={len(buckets)} items={len(items)} "
        f"tab_items={len(all_tab_items)}"
    )


if __name__ == "__main__":
    main()
