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

sys.path.insert(0, str(Path(__file__).resolve().parent))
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


def drop_ore_loot(block_id: str, raw_item: str) -> dict:
    """MC 26.4.1 ore loot table matching upstream Silk Touch + Fortune + explosion_decay."""
    return {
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
                                "name": f"{NS}:{block_id}",
                            },
                            {
                                "type": "minecraft:item",
                                "modifier": [
                                    {
                                        "type": "minecraft:apply_bonus",
                                        "enchantment": "minecraft:fortune",
                                        "formula": "minecraft:ore_drops",
                                    },
                                    {"type": "minecraft:explosion_decay"},
                                ],
                                "name": raw_item,
                            },
                        ],
                    }
                ],
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id}",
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
            loot=drop_ore_loot(bid, raw_drop),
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
            {
                "template": "minecraft:bookshelf",
                "properties": {"hardness": 1.5, "sounds": "minecraft:oak_planks"},
                "state_properties": {"axis": {"type": "enum", "values": ["x", "y", "z"]}},
                "default_state": {"axis": "y"},
                "item": True,
            },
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
        loot={
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:ancient_soulberries"}],
                }
            ],
            "random_sequence": f"{NS}:blocks/ancient_cavevines",
        },
    )
    add_block(
        "ancient_cavevines_plant",
        {
            "template": "minecraft:cave_vines_plant",
            "properties": {"hardness": 0.0, "sounds": "minecraft:grass_block", "light": 10},
            "item": False,
        },
        loot={
            "type": "minecraft:block",
            "pools": [],
            "random_sequence": f"{NS}:blocks/ancient_cavevines_plant",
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
                "light_level": 15,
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


# Single-item / concrete tag expansion for standalone MC 26.4.1 recipes (avoids unresolved #c: tags).
TAG_TO_ITEMS: dict[str, str | list[str]] = {
    "allthemodium:ancient_chiseled_stone_bricks": f"{NS}:ancient_chiseled_stone_bricks",
    "allthemodium:ancient_cracked_stone_bricks": f"{NS}:ancient_cracked_stone_bricks",
    "allthemodium:ancient_mossy_stone": f"{NS}:ancient_mossy_stone",
    "allthemodium:ancient_planks": f"{NS}:ancient_planks",
    "allthemodium:ancient_polished_stone": f"{NS}:ancient_polished_stone",
    "allthemodium:ancient_smooth_stone": f"{NS}:ancient_smooth_stone",
    "allthemodium:ancient_stone": f"{NS}:ancient_stone",
    "allthemodium:ancient_stone_bricks": f"{NS}:ancient_stone_bricks",
    "allthemodium:demonic_planks": f"{NS}:demonic_planks",
    "allthemodium:soul_planks": f"{NS}:soul_planks",
    "c:dusts/allthemodium": f"{NS}:allthemodium_dust",
    "c:dusts/vibranium": f"{NS}:vibranium_dust",
    "c:dusts/unobtainium": f"{NS}:unobtainium_dust",
    "c:ingots/allthemodium": f"{NS}:allthemodium_ingot",
    "c:ingots/vibranium": f"{NS}:vibranium_ingot",
    "c:ingots/unobtainium": f"{NS}:unobtainium_ingot",
    "c:ingots/vibranium_allthemodium_alloy": f"{NS}:vibranium_allthemodium_alloy_ingot",
    "c:ingots/unobtainium_allthemodium_alloy": f"{NS}:unobtainium_allthemodium_alloy_ingot",
    "c:ingots/unobtainium_vibranium_alloy": f"{NS}:unobtainium_vibranium_alloy_ingot",
    "c:nuggets/allthemodium": f"{NS}:allthemodium_nugget",
    "c:nuggets/vibranium": f"{NS}:vibranium_nugget",
    "c:nuggets/unobtainium": f"{NS}:unobtainium_nugget",
    "c:ores/allthemodium": [f"{NS}:allthemodium_ore", f"{NS}:allthemodium_slate_ore"],
    "c:ores/vibranium": [f"{NS}:vibranium_ore", f"{NS}:other_vibranium_ore"],
    "c:ores/unobtainium": f"{NS}:unobtainium_ore",
    "c:raw_materials/allthemodium": f"{NS}:raw_allthemodium",
    "c:raw_materials/vibranium": f"{NS}:raw_vibranium",
    "c:raw_materials/unobtainium": f"{NS}:raw_unobtainium",
    "c:storage_blocks/allthemodium": f"{NS}:allthemodium_block",
    "c:storage_blocks/vibranium": f"{NS}:vibranium_block",
    "c:storage_blocks/unobtainium": f"{NS}:unobtainium_block",
    "c:storage_blocks/raw_allthemodium": f"{NS}:raw_allthemodium_block",
    "c:storage_blocks/raw_vibranium": f"{NS}:raw_vibranium_block",
    "c:storage_blocks/raw_unobtainium": f"{NS}:raw_unobtainium_block",
    "c:storage_blocks/vibranium_allthemodium_alloy": f"{NS}:vibranium_allthemodium_alloy_block",
    "c:storage_blocks/unobtainium_allthemodium_alloy": f"{NS}:unobtainium_allthemodium_alloy_block",
    "c:storage_blocks/unobtainium_vibranium_alloy": f"{NS}:unobtainium_vibranium_alloy_block",
}


def _flatten_ing(ing: object) -> str | list[str] | None:
    """Convert a 1.21.1 ingredient object into MC 26.4.1 flat string (or list of strings).

    Returns None if the ingredient references an unported foreign mod item or tag.
    """
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing:
            iid = ing["item"]
            if iid.startswith(f"{NS}:") or iid.startswith("minecraft:"):
                return iid
            return None
        if "tag" in ing:
            return TAG_TO_ITEMS.get(ing["tag"])
    if isinstance(ing, list):
        out: list[str] = []
        for elem in ing:
            f = _flatten_ing(elem)
            if f is None:
                return None
            if isinstance(f, list):
                out.extend(f)
            else:
                out.append(f)
        return out[0] if len(out) == 1 else out
    return None


def _convert_vanilla_recipe(d: dict, declared_ids: set[str]) -> dict | None:
    """Convert a 1.21.1 `minecraft:*` recipe to Horizon 26.4.1 flat schema."""
    rtype = d.get("type", "")
    if not rtype.startswith("minecraft:"):
        return None
    result = d.get("result")
    if not isinstance(result, dict):
        return None
    rid = result.get("id", "")
    if not (rid.startswith("minecraft:") or rid in declared_ids):
        return None

    out: dict = {"type": rtype}
    if "category" in d:
        out["category"] = d["category"]
    if "group" in d:
        out["group"] = d["group"]

    if rtype == "minecraft:crafting_shaped":
        key = {}
        for k, v in d.get("key", {}).items():
            fv = _flatten_ing(v)
            if fv is None:
                return None
            key[k] = fv
        out["pattern"] = d["pattern"]
        out["key"] = key
    elif rtype == "minecraft:crafting_shapeless":
        ings = []
        for v in d.get("ingredients", []):
            fv = _flatten_ing(v)
            if fv is None:
                return None
            ings.append(fv)
        out["ingredients"] = ings
    elif rtype in ("minecraft:smelting", "minecraft:blasting", "minecraft:smoking", "minecraft:campfire_cooking"):
        fi = _flatten_ing(d.get("ingredient"))
        if fi is None:
            return None
        out["ingredient"] = fi
        if "experience" in d:
            out["experience"] = d["experience"]
        if "cookingtime" in d:
            out["cookingtime"] = d["cookingtime"]
    elif rtype == "minecraft:stonecutting":
        fi = _flatten_ing(d.get("ingredient"))
        if fi is None:
            return None
        out["ingredient"] = fi
    elif rtype == "minecraft:smithing_transform":
        for field in ("template", "base", "addition"):
            fv = _flatten_ing(d.get(field))
            if fv is None:
                return None
            out[field] = fv
    else:
        return None

    # Normalize result
    res_out = {"id": rid}
    if result.get("count", 1) != 1:
        res_out["count"] = result["count"]
    elif rtype in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless", "minecraft:stonecutting"):
        res_out["count"] = result.get("count", 1)
    out["result"] = res_out
    return out


def build_recipes(declared_ids: set[str]) -> tuple[int, int]:
    """Import all valid standalone upstream `minecraft:*` recipes + missing alloy/stripped recipes."""
    import zipfile

    written: dict[str, dict] = {}
    skipped = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not (name.startswith(f"data/{NS}/recipe/") and name.endswith(".json")):
                continue
            rel = name[len(f"data/{NS}/recipe/") : -5]
            raw = json.loads(z.read(name))
            conv = _convert_vanilla_recipe(raw, declared_ids)
            if conv is None:
                skipped += 1
                continue
            write_recipe(rel, conv)
            written[rel] = conv

    # Ensure alloy dust smelting recipes exist (not present as minecraft:smelting in upstream).
    for alloy in (
        "vibranium_allthemodium_alloy",
        "unobtainium_allthemodium_alloy",
        "unobtainium_vibranium_alloy",
    ):
        rel = f"smelting/{alloy}_ingot_from_dust"
        if rel not in written:
            r = {
                "type": "minecraft:smelting",
                "ingredient": f"{NS}:{alloy}_dust",
                "result": {"id": f"{NS}:{alloy}_ingot"},
                "experience": 4.0,
                "cookingtime": 200,
            }
            write_recipe(rel, r)
            written[rel] = r

    # Ensure stripped logs also craft into 4 planks.
    for wood in ("ancient", "demonic", "soul"):
        rel = f"{wood}_planks_from_stripped_{wood}_log"
        if rel not in written:
            r = {
                "type": "minecraft:crafting_shapeless",
                "ingredients": [f"{NS}:stripped_{wood}_log"],
                "result": {"id": f"{NS}:{wood}_planks", "count": 4},
            }
            write_recipe(rel, r)
            written[rel] = r

    # Ensure teleport pad recipe exists if not already imported.
    if "teleport_pad" not in written:
        r = {
            "type": "minecraft:crafting_shaped",
            "pattern": ["NNN", "EPE", "NNN"],
            "key": {
                "N": f"{NS}:allthemodium_nugget",
                "E": "minecraft:ender_pearl",
                "P": "minecraft:obsidian",
            },
            "result": {"id": f"{NS}:teleport_pad", "count": 1},
        }
        write_recipe("teleport_pad", r)
        written["teleport_pad"] = r

    # Generate MC 26.4.1 recipe-unlock advancements (plural `recipes`, flat `items`).
    adv_count = 0
    for rel, r in sorted(written.items()):
        if "ingredients" in r:
            cands = r["ingredients"]
        elif "key" in r:
            cands = list(r["key"].values())
        elif "addition" in r:
            cands = [r["addition"], r["template"]]
        else:
            cands = [r["ingredient"]]
        trig = cands[0]
        if isinstance(trig, list):
            trig = trig[0]
        crit = "has_" + trig.split(":")[-1].replace("/", "_")
        cc.write_json(
            DATA_DIR / "advancement" / "recipes" / "misc" / f"{rel}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": {
                    crit: {
                        "trigger": "minecraft:inventory_changed",
                        "conditions": {"items": [{"items": trig}]},
                    },
                    "has_the_recipe": {
                        "trigger": "minecraft:recipe_unlocked",
                        "conditions": {"recipes": [f"{NS}:{rel}"]},
                    },
                },
                "requirements": [["has_the_recipe", crit]],
                "rewards": {"recipes": [f"{NS}:{rel}"]},
            },
        )
        adv_count += 1
    return len(written), adv_count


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

    # Vanilla block tags (concrete allthemodium IDs only, replace: false).
    woods = ("ancient", "demonic", "soul")
    all_logs = [
        f"{NS}:ancient_log_0", f"{NS}:ancient_log_1", f"{NS}:ancient_log_2", f"{NS}:stripped_ancient_log",
        f"{NS}:demonic_log", f"{NS}:stripped_demonic_log",
        f"{NS}:soul_log", f"{NS}:soul_log_0", f"{NS}:soul_log_1", f"{NS}:soul_log_2", f"{NS}:stripped_soul_log",
    ]
    stone_bases = [
        "ancient_stone", "ancient_smooth_stone", "ancient_polished_stone", "ancient_mossy_stone",
        "ancient_stone_brick", "ancient_chiseled_stone_brick", "ancient_cracked_stone_brick",
    ]
    write_tag(MC_TAGS_DIR / "block", "mineable/pickaxe", sorted(set(pickaxe)))
    write_tag(MC_TAGS_DIR / "block", "mineable/axe", sorted(set(axe)))
    write_tag(MC_TAGS_DIR / "block", "needs_diamond_tool", [f"{NS}:allthemodium_ore", f"{NS}:allthemodium_slate_ore"])
    write_tag(MC_TAGS_DIR / "block", "climbable", [f"{NS}:ancient_cavevines", f"{NS}:ancient_cavevines_plant"])
    write_tag(MC_TAGS_DIR / "block", "dirt", [f"{NS}:ancient_dirt", f"{NS}:ancient_grass", f"{NS}:ancient_podzol"])
    write_tag(MC_TAGS_DIR / "block", "leaves", [f"{NS}:{w}_leaves" for w in woods] + [f"{NS}:{w}_leaves_bottom" for w in woods])
    write_tag(MC_TAGS_DIR / "block", "logs", all_logs)
    write_tag(MC_TAGS_DIR / "block", "planks", [f"{NS}:{w}_planks" for w in woods])
    write_tag(MC_TAGS_DIR / "block", "fences", [f"{NS}:{w}_wooden_fence" for w in woods])
    write_tag(MC_TAGS_DIR / "block", "fence_gates", [f"{NS}:{w}_wooden_fence_gate" for w in woods])
    write_tag(MC_TAGS_DIR / "block", "doors", [f"{NS}:{w}_door" for w in woods])
    write_tag(MC_TAGS_DIR / "block", "trapdoors", [f"{NS}:{w}_trap_door" for w in woods])
    write_tag(MC_TAGS_DIR / "block", "slabs", [f"{NS}:{w}_wooden_slabs" for w in woods] + [f"{NS}:{b}_slabs" for b in stone_bases])
    write_tag(MC_TAGS_DIR / "block", "stairs", [f"{NS}:{w}_wooden_stairs" for w in woods] + [f"{NS}:{b}_stairs" for b in stone_bases])
    write_tag(MC_TAGS_DIR / "block", "walls", [f"{NS}:{b}_wall" for b in stone_bases])
    write_tag(MC_TAGS_DIR / "block", "saplings", [f"{NS}:{w}_sapling" for w in woods])

    # Vanilla item tags (armor, tools, piglin safety, trimmable).
    all_armor = [f"{NS}:{t}_{p}" for t in ("allthemodium", "vibranium", "unobtainium") for p in ("helmet", "chestplate", "leggings", "boots")]
    write_tag(MC_TAGS_DIR / "item", "head_armor", [f"{NS}:{t}_helmet" for t in ("allthemodium", "vibranium", "unobtainium")])
    write_tag(MC_TAGS_DIR / "item", "chest_armor", [f"{NS}:{t}_chestplate" for t in ("allthemodium", "vibranium", "unobtainium")])
    write_tag(MC_TAGS_DIR / "item", "leg_armor", [f"{NS}:{t}_leggings" for t in ("allthemodium", "vibranium", "unobtainium")])
    write_tag(MC_TAGS_DIR / "item", "foot_armor", [f"{NS}:{t}_boots" for t in ("allthemodium", "vibranium", "unobtainium")])
    write_tag(MC_TAGS_DIR / "item", "trimmable_armor", all_armor)
    write_tag(MC_TAGS_DIR / "item", "piglin_safe_armor", all_armor)
    write_tag(MC_TAGS_DIR / "item", "swords", [f"{NS}:{t}_sword" for t in ("allthemodium", "vibranium", "unobtainium", "alloy")])
    write_tag(MC_TAGS_DIR / "item", "pickaxes", [f"{NS}:{t}_pickaxe" for t in ("allthemodium", "vibranium", "unobtainium")] + [f"{NS}:alloy_pick", f"{NS}:alloy_paxel"])
    write_tag(MC_TAGS_DIR / "item", "axes", [f"{NS}:{t}_axe" for t in ("allthemodium", "vibranium", "unobtainium", "alloy")])
    write_tag(MC_TAGS_DIR / "item", "shovels", [f"{NS}:{t}_shovel" for t in ("allthemodium", "vibranium", "unobtainium", "alloy")])
    write_tag(MC_TAGS_DIR / "item", "hoes", [f"{NS}:{t}_hoe" for t in ("allthemodium", "vibranium", "unobtainium")])


def main() -> None:
    # 1. Wire player's local jar as client-only external layer (ARR compliance).
    import re

    toml_path = MOD_DIR / "horizon-mod.toml"
    toml = toml_path.read_text()
    if "[[jar]]" in toml:
        # use-jar refuses to re-add a listed jar: just pin `take` to the client namespace.
        toml = re.sub(r'(?m)^take = \[.*\]$', 'take = ["assets/allthemodium"]', toml)
        toml_path.write_text(toml)
    else:
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/allthemodium"])
    # NOTE: `assets/minecraft/atlases/armor_trims.json` from the 1.21.1 jar is deliberately NOT taken:
    # it targets the pre-26.x `trims/models/armor/*` layout and only produces atlas errors.

    # 3. Clean & regenerate clean-room data/.
    clean_dir(DATA_DIR)
    clean_dir(MC_TAGS_DIR)

    block_items, pickaxe, axe = build_blocks()
    buckets = build_fluids()
    items = build_items()
    build_entity_and_loot()
    declared_ids = set(items) | set(buckets) | set(block_items)
    n_recipes, n_adv = build_recipes(declared_ids)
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

    import build_assets  # sibling module (tools/)

    n_items, n_tex = build_assets.write_assets(all_tab_items)
    print(f"[ARR_USE_JAR] assets: item_defs={n_items} atlas_textures={n_tex} (0 upstream bytes bundled)")
    print(
        f"[ARR_USE_JAR] Generated clean-room data: "
        f"blocks={len(block_items) + 2} fluids={len(buckets)} items={len(items)} "
        f"recipes={n_recipes} adv={n_adv} tab_items={len(all_tab_items)}"
    )


if __name__ == "__main__":
    main()
