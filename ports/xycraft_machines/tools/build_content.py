#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 definitions for XyCraft Machines.

Asset policy: ARR_USE_JAR
- NEVER copy upstream textures, models, sounds, lang, or data files into mod/ or .hmod.
- All block, item, fluid, creative tab, loot table, and recipe JSONs written here are
  clean-room Horizon 26.4.1 declarations referencing only `xycraft_machines` and `minecraft`.
- Upstream visual/audio assets are wired solely via `[[jar]]` external layer (`use-jar`),
  which records the verified SHA-512 and stages the jar outside mod/ and .hmod.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/xycraft_machines-0.7.53.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "xycraft_machines"
ASSET_POLICY = "ARR_USE_JAR"
TAKE_PREFIXES = [
    "assets/xycraft_machines",
    "assets/minecraft/textures/models/armor/aluminum_hover_pack_layer_1.png",
]

# Clean-room block declarations (name -> dict)
# NOTE: `sounds` MUST be a real vanilla block ID (never sound-group names like "metal"/"wood").
BLOCKS: dict[str, dict] = {
    "machine_base": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "resin_block": {"template": "minecraft:slime_block", "hardness": 0.5, "resistance": 0.5, "sounds": "minecraft:slime_block", "occludes": False},
    "water_block": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "planter": {"template": "minecraft:farmland", "hardness": 2.0, "resistance": 4.0, "sounds": "minecraft:dirt", "random_ticks": True},
    "ignition_plate": {"template": "minecraft:iron_block", "hardness": 2.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "fluid_void": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "light_field": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:glass", "light": 7, "occludes": False},
    "extractor": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "void_container": {"template": "minecraft:obsidian", "hardness": 4.0, "resistance": 12.0, "sounds": "minecraft:stone", "requires_tool": True},
    "fabricator": {"template": "minecraft:crafting_table", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "soaryn_box": {"template": "minecraft:iron_block", "hardness": 2.5, "resistance": 6.0, "sounds": "minecraft:iron_block"},
    "charger": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "stake": {"template": "minecraft:oak_fence", "hardness": 1.0, "resistance": 2.0, "sounds": "minecraft:white_wool", "occludes": False},
    "valve": {"template": "minecraft:iron_block", "hardness": 3.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "item_io": {"template": "minecraft:iron_block", "hardness": 3.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "hydro_pump": {"template": "minecraft:iron_block", "hardness": 2.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False},
    "illumination_field": {"template": "minecraft:glass", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:glass", "light": 15, "occludes": False},
    "hover_pylon": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False},
    "collector": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "item_selector": {"template": "minecraft:iron_block", "hardness": 50.0, "resistance": 3600000.0, "sounds": "minecraft:iron_block"},
    "fluid_selector": {"template": "minecraft:iron_block", "hardness": 50.0, "resistance": 3600000.0, "sounds": "minecraft:iron_block"},
    "nitrogen_extractor": {"template": "minecraft:iron_block", "hardness": 3.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "engineering_table": {"template": "minecraft:crafting_table", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block"},
    "flare": {"template": "minecraft:torch", "hardness": 0.0, "resistance": 0.0, "sounds": "minecraft:stone", "light": 15, "occludes": False, "item": False},
    "power_core": {"template": "minecraft:iron_block", "hardness": 4.0, "resistance": 10.0, "sounds": "minecraft:iron_block", "light": 11, "requires_tool": True},
    "proto": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "pipe_fluid": {"template": "minecraft:glass", "hardness": 1.5, "resistance": 3.0, "sounds": "minecraft:iron_block", "occludes": False},
    "pipe_energy": {"template": "minecraft:glass", "hardness": 1.5, "resistance": 3.0, "sounds": "minecraft:iron_block", "occludes": False},
    "buffer": {"template": "minecraft:oak_planks", "hardness": 2.5, "resistance": 5.0, "sounds": "minecraft:oak_planks"},
    "isolator": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "hardened_gravel": {"template": "minecraft:gravel", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:gravel"},
    "hardened_sand": {"template": "minecraft:sand", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:sand"},
    "hardened_red_sand": {"template": "minecraft:red_sand", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:red_sand"},
    "coagulated_water": {"template": "minecraft:blue_ice", "hardness": 1.5, "resistance": 3.0, "sounds": "minecraft:glass"},
    "coagulated_lava": {"template": "minecraft:magma_block", "hardness": 2.0, "resistance": 4.0, "sounds": "minecraft:stone", "light": 12},
    "mekanical_condenser": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "mekanical_evaporator": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
}

# Clean-room item declarations (name -> dict)
ITEMS: dict[str, dict] = {
    "copper_nugget": {"template": "minecraft:iron_nugget"},
    "iron_sheet": {"template": "minecraft:iron_ingot"},
    "copper_sheet": {"template": "minecraft:copper_ingot"},
    "gold_sheet": {"template": "minecraft:gold_ingot"},
    "aluminum_sheet": {"template": "minecraft:iron_ingot"},
    "aluminum_dust": {"template": "minecraft:sugar"},
    "aluminum_dirty_dust": {"template": "minecraft:gunpowder"},
    "aluminum_shard": {"template": "minecraft:amethyst_shard"},
    "aluminum_crystal": {"template": "minecraft:amethyst_shard"},
    "aluminum_clump": {"template": "minecraft:raw_iron"},
    "port_fluid": {"template": "minecraft:iron_ingot"},
    "port_item": {"template": "minecraft:iron_ingot"},
    "port_energy": {"template": "minecraft:iron_ingot"},
    "port_chemical": {"template": "minecraft:iron_ingot"},
    "flare_rod": {"template": "minecraft:blaze_rod", "max_stack_size": 1},
    "aluminum_wrench": {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    "dye_palette": {"template": "minecraft:paper", "max_stack_size": 1},
    "resin_ball": {"template": "minecraft:slime_ball"},
    "gauntlet": {"template": "minecraft:iron_pickaxe", "max_stack_size": 1},
    "gauntlet_improved": {"template": "minecraft:diamond_pickaxe", "max_stack_size": 1},
    "gauntlet_perfected": {"template": "minecraft:netherite_pickaxe", "max_stack_size": 1, "rarity": "rare"},
    "durable_cell": {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    "creative_cell": {"template": "minecraft:nether_star", "max_stack_size": 1, "rarity": "epic"},
    "hover_pack": {"template": "minecraft:iron_chestplate", "max_stack_size": 1},
    "scanner": {"template": "minecraft:iron_helmet", "max_stack_size": 1},
    "tablet": {"template": "minecraft:book", "max_stack_size": 1},
    "foil": {"template": "minecraft:paper"},
    "module_silk_touch": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_fortune": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_efficiency": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_area_survey": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_vein_logic": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_tree_focus": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_mining_mk1": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_mining_mk2": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "uncommon"},
    "module_mining_mk3": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "module_environmental": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_auto_smelt": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_tunneler": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "module_prospector": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "module_archon_affinity": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "module_bastille": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "module_protection": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_movement_speed": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_totem_consumer": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "module_step_assist": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_looting": {"template": "minecraft:paper", "max_stack_size": 1},
    "module_hunter": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "module_snipe": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "incomplete_processor": {"template": "minecraft:iron_ingot"},
    "slag": {"template": "minecraft:coal"},
    "steel": {"template": "minecraft:iron_ingot"},
    "alloy": {"template": "minecraft:iron_ingot"},
    "sulfur": {"template": "minecraft:glowstone_dust"},
    "polymer_resin": {"template": "minecraft:slime_ball"},
    "flour": {"template": "minecraft:sugar"},
    "dough": {"template": "minecraft:bread"},
    "flatter_dough": {"template": "minecraft:bread"},
    "curds": {"template": "minecraft:egg"},
    "whey": {"template": "minecraft:glass_bottle"},
    "cheese": {"template": "minecraft:bread"},
    "noodles": {"template": "minecraft:bread"},
    "hushpuppies": {"template": "minecraft:cooked_chicken"},
    "pasta": {"template": "minecraft:mushroom_stew"},
    "cake_base": {"template": "minecraft:bread"},
    "kilogram_cake": {"template": "minecraft:cake"},
    "ice_cream": {"template": "minecraft:cookie"},
}

# Clean-room fluid appearance declarations (name -> ARGB tint)
FLUIDS: dict[str, int] = {
    "steam": 0xFFE6EEF2,
    "ore_slurry": 0xFF7D746D,
    "super_heated_ore": 0xFFD9642B,
    "redstone_slurry": 0xFFB81E1E,
    "nitrogen": 0xFFD4ECFF,
    "sulfuric_acid": 0xFFCBD43B,
    "liquid_dye": 0xFFA252E8,
    "crude_oil": 0xFF1F1D1B,
    "heavy_oil_residue": 0xFF332924,
    "fuel": 0xFFD9B24C,
    "bio_fuel": 0xFF7BA83B,
    "liquid_nitrogen": 0xFF88D0F5,
    "coolant": 0xFF42B8C9,
    "cryo_coolant": 0xFF66E2FF,
    "salt_water": 0xFF4B84A8,
    "resin": 0xFFC27A2E,
    "batter": 0xFFE6CFA3,
    "cooking_oil": 0xFFDBBD48,
    "shaken_milk": 0xFFF7F5EE,
}

# Clean-room vanilla-compatible recipes under data/xycraft_machines/recipe/
RECIPES: dict[str, dict] = {
    "machine_base": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IRI", "RCR", "IRI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "R": "minecraft:redstone",
            "C": "minecraft:cobblestone",
        },
        "result": {"id": f"{NS}:machine_base", "count": 2},
    },
    "aluminum_wrench": {
        "type": "minecraft:crafting_shaped",
        "category": "equipment",
        "pattern": [" I ", " II", "I  "],
        "key": {"I": "minecraft:iron_ingot"},
        "result": {"id": f"{NS}:aluminum_wrench", "count": 1},
    },
    "port_item": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": ["minecraft:iron_ingot", "minecraft:hopper"],
        "result": {"id": f"{NS}:port_item", "count": 4},
    },
    "port_fluid": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": ["minecraft:iron_ingot", "minecraft:bucket"],
        "result": {"id": f"{NS}:port_fluid", "count": 4},
    },
    "port_energy": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": ["minecraft:iron_ingot", "minecraft:redstone"],
        "result": {"id": f"{NS}:port_energy", "count": 4},
    },
    "port_chemical": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": ["minecraft:iron_ingot", "minecraft:glass_bottle"],
        "result": {"id": f"{NS}:port_chemical", "count": 4},
    },
    "water_block": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IWI", "WBW", "IWI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "W": "minecraft:water_bucket",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:water_block", "count": 1},
    },
    "fluid_void": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IOI", "OBO", "IOI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "O": "minecraft:obsidian",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:fluid_void", "count": 1},
    },
    "valve": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["FPF", "PBP", "FPF"],
        "key": {
            "F": f"{NS}:port_fluid",
            "P": "minecraft:glass",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:valve", "count": 1},
    },
    "item_io": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IPI", "PBP", "IPI"],
        "key": {
            "I": f"{NS}:port_item",
            "P": "minecraft:hopper",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:item_io", "count": 1},
    },
    "buffer": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["WPW", "PCP", "WPW"],
        "key": {
            "W": "#minecraft:planks",
            "P": f"{NS}:port_item",
            "C": "minecraft:chest",
        },
        "result": {"id": f"{NS}:buffer", "count": 1},
    },
    "extractor": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IPI", "ABA", "ADA"],
        "key": {
            "I": f"{NS}:port_item",
            "P": "minecraft:piston",
            "A": "minecraft:iron_ingot",
            "B": f"{NS}:machine_base",
            "D": "minecraft:pointed_dripstone",
        },
        "result": {"id": f"{NS}:extractor", "count": 1},
    },
    "collector": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": [" E ", "RPR", "IBI"],
        "key": {
            "E": "minecraft:ender_pearl",
            "R": "minecraft:redstone",
            "P": f"{NS}:port_item",
            "I": "minecraft:iron_ingot",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:collector", "count": 1},
    },
    "hydro_pump": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IFI", "WBW", "IPI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "F": f"{NS}:port_fluid",
            "W": "minecraft:water_bucket",
            "B": f"{NS}:machine_base",
            "P": "minecraft:piston",
        },
        "result": {"id": f"{NS}:hydro_pump", "count": 1},
    },
    "light_field": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GLG", "LBL", "GLG"],
        "key": {
            "G": "minecraft:glowstone_dust",
            "L": "minecraft:sea_lantern",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:light_field", "count": 1},
    },
    "illumination_field": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GGG", "GLG", "GEG"],
        "key": {
            "G": "minecraft:glass",
            "L": "minecraft:glowstone",
            "E": f"{NS}:port_energy",
        },
        "result": {"id": f"{NS}:illumination_field", "count": 1},
    },
    "ignition_plate": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["F F", "RBR", "III"],
        "key": {
            "F": "minecraft:flint_and_steel",
            "R": "minecraft:redstone",
            "B": f"{NS}:machine_base",
            "I": "minecraft:iron_ingot",
        },
        "result": {"id": f"{NS}:ignition_plate", "count": 1},
    },
    "planter": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["DDD", "RBR", "III"],
        "key": {
            "D": "minecraft:dirt",
            "R": "minecraft:bone_meal",
            "B": f"{NS}:machine_base",
            "I": "minecraft:iron_ingot",
        },
        "result": {"id": f"{NS}:planter", "count": 1},
    },
    "hover_pylon": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": [" F ", "EPE", "IBI"],
        "key": {
            "F": "minecraft:feather",
            "E": f"{NS}:port_energy",
            "P": "minecraft:ender_pearl",
            "I": "minecraft:iron_ingot",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:hover_pylon", "count": 1},
    },
    "stake": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": ["minecraft:white_wool", "minecraft:stick", "minecraft:string"],
        "result": {"id": f"{NS}:stake", "count": 1},
    },
    "flare_rod": {
        "type": "minecraft:crafting_shaped",
        "category": "equipment",
        "pattern": ["  G", " R ", "I  "],
        "key": {
            "G": "minecraft:glowstone_dust",
            "R": "minecraft:blaze_rod",
            "I": "minecraft:iron_ingot",
        },
        "result": {"id": f"{NS}:flare_rod", "count": 1},
    },
    "durable_cell": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IRI", "RCR", "IRI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "R": "minecraft:redstone",
            "C": "minecraft:copper_ingot",
        },
        "result": {"id": f"{NS}:durable_cell", "count": 1},
    },
    "resin_block_pack": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["RRR", "RRR", "RRR"],
        "key": {"R": f"{NS}:resin_ball"},
        "result": {"id": f"{NS}:resin_block", "count": 1},
    },
    "resin_block_unpack": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": [f"{NS}:resin_block"],
        "result": {"id": f"{NS}:resin_ball", "count": 9},
    },
    "copper_nugget_unpack": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": ["minecraft:copper_ingot"],
        "result": {"id": f"{NS}:copper_nugget", "count": 9},
    },
    "copper_ingot_pack": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["NNN", "NNN", "NNN"],
        "key": {"N": f"{NS}:copper_nugget"},
        "result": {"id": "minecraft:copper_ingot", "count": 1},
    },
    "gauntlet_perfected_smithing": {
        "type": "minecraft:smithing_transform",
        "template": "minecraft:netherite_upgrade_smithing_template",
        "base": f"{NS}:gauntlet_improved",
        "addition": "minecraft:netherite_ingot",
        "result": {"id": f"{NS}:gauntlet_perfected", "count": 1},
    },
}


def clean_generated_data() -> None:
    """Remove previously generated data/ and ensure mod/assets/ stays empty (ARR policy)."""
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets_dir.mkdir(parents=True, exist_ok=True)


def write_blocks() -> int:
    for name, spec in BLOCKS.items():
        props: dict = {
            "hardness": spec["hardness"],
            "explosion_resistance": spec["resistance"],
            "sounds": spec["sounds"],
        }
        if "light" in spec:
            props["light"] = spec["light"]
        if spec.get("requires_tool"):
            props["requires_tool"] = True
        if "occludes" in spec:
            props["occludes"] = spec["occludes"]
        if spec.get("random_ticks"):
            props["random_ticks"] = True
        doc: dict = {
            "template": spec["template"],
            "item": spec.get("item", True),
            "properties": props,
        }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json", doc)
    return len(BLOCKS)


def write_items() -> int:
    for name, spec in ITEMS.items():
        doc: dict = {"template": spec["template"]}
        if "max_stack_size" in spec:
            doc["max_stack_size"] = spec["max_stack_size"]
        if "rarity" in spec:
            doc["rarity"] = spec["rarity"]
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{name}.json", doc)
    return len(ITEMS)


def write_fluids() -> int:
    for name, tint in FLUIDS.items():
        doc = {
            "sprite": "minecraft:block/water_still",
            "tint": tint,
        }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "fluid" / f"{name}.json", doc)
    return len(FLUIDS)


def write_creative_tab() -> None:
    items = [f"{NS}:{name}" for name, spec in BLOCKS.items() if spec.get("item", True)]
    items += [f"{NS}:{name}" for name in ITEMS]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "xycraft_machines_tab.json",
        {
            "title": "itemGroup.xycraft_machines_tab",
            "icon": f"{NS}:machine_base",
            "items": items,
        },
    )


def write_loot_tables() -> int:
    count = 0
    for name, spec in BLOCKS.items():
        if not spec.get("item", True):
            continue
        table = {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        }
        cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{name}.json", table)
        count += 1
    return count


def write_recipes() -> int:
    for name, doc in RECIPES.items():
        cc.write_json(MOD_DIR / "data" / NS / "recipe" / f"{name}.json", doc)
    return len(RECIPES)


def wire_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest and JAR_PATH.exists():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
        print(f"[ARR_USE_JAR] Wired external jar layer for {JAR_PATH.name}")
    elif "[[jar]]" in manifest:
        print(f"[ARR_USE_JAR] External jar layer already declared in horizon-mod.toml")
    else:
        print(f"[ARR_USE_JAR] Warning: source jar not found at {JAR_PATH}")


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    clean_generated_data()
    n_blocks = write_blocks()
    n_items = write_items()
    n_fluids = write_fluids()
    write_creative_tab()
    n_loot = write_loot_tables()
    n_recipes = write_recipes()
    wire_use_jar()
    print(
        f"[ARR_USE_JAR] Generated clean-room Horizon 26.4.1 data: "
        f"blocks={n_blocks} items={n_items} fluids={n_fluids} loot={n_loot} recipes={n_recipes} "
        f"(mod/assets/ kept empty)"
    )


if __name__ == "__main__":
    main()
