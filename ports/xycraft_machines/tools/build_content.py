#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 definitions and visual overrides for XyCraft Machines.

Asset policy: ARR_USE_JAR
- NEVER copy upstream textures, models, sounds, or lang files into mod/ or .hmod.
- Emits clean-room Horizon 26.4.1 block/item/fluid/creative_tab/loot_table/recipe/tag JSONs.
- Emits clean-room MC 26.4.1 blockstates, vanilla-compatible block/item models (zero custom
  loaders), exact 103 item definitions, assets/minecraft/atlases/blocks.json, and 4 procedural
  16x16 RGBA CloudFX backdrop PNGs (replacing the jar's non-PNG xycraft_core:fxsprite).
- Upstream visual/audio assets are wired solely via `[[jar]]` external layer (`use-jar`),
  which records the verified SHA-512 and stages the jar outside mod/ and .hmod.
"""
from __future__ import annotations

import json
import math
import shutil
import struct
import sys
import zlib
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

# Inset for inner CloudFX cube prevents Z-fighting with outer cutout overlays.
CLOUD_MIN = 0.02
CLOUD_MAX = 15.98

# Clean-room procedural 16x16 seamless CloudFX palettes (low RGB, high RGB)
CLOUD_PALETTES: dict[str, tuple[tuple[int, int, int], tuple[int, int, int]]] = {
    "cloud_blue": ((18, 92, 185), (88, 200, 255)),
    "cloud_intense": ((32, 148, 228), (156, 242, 255)),
    "cloud_heat": ((185, 62, 14), (255, 178, 60)),
    "cloud_void": ((28, 12, 52), (96, 48, 144)),
}

# Clean-room block declarations (name -> dict).
# All templates are property-free (or full cubes) to avoid silent blockstate-variant fallback.
# NOTE: `sounds` MUST be a real vanilla block ID (never sound-group names like "metal"/"wood").
BLOCKS: dict[str, dict] = {
    "machine_base": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "resin_block": {"template": "minecraft:slime_block", "hardness": 0.5, "resistance": 0.5, "sounds": "minecraft:slime_block", "occludes": False},
    "water_block": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "planter": {"template": "minecraft:dirt", "hardness": 2.0, "resistance": 4.0, "sounds": "minecraft:dirt", "random_ticks": True},
    "ignition_plate": {"template": "minecraft:iron_block", "hardness": 2.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "fluid_void": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "light_field": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:glass", "light": 7, "occludes": False},
    "extractor": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True, "occludes": False},
    "void_container": {"template": "minecraft:obsidian", "hardness": 4.0, "resistance": 12.0, "sounds": "minecraft:stone", "requires_tool": True},
    "fabricator": {"template": "minecraft:crafting_table", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "soaryn_box": {"template": "minecraft:iron_block", "hardness": 2.5, "resistance": 6.0, "sounds": "minecraft:iron_block"},
    "charger": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "stake": {"template": "minecraft:oak_planks", "hardness": 1.0, "resistance": 2.0, "sounds": "minecraft:white_wool", "occludes": False},
    "valve": {"template": "minecraft:iron_block", "hardness": 3.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "item_io": {"template": "minecraft:iron_block", "hardness": 3.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "hydro_pump": {"template": "minecraft:iron_block", "hardness": 2.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False},
    "illumination_field": {"template": "minecraft:glass", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:glass", "light": 15, "occludes": False},
    "hover_pylon": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False},
    "collector": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True, "occludes": False},
    "item_selector": {"template": "minecraft:iron_block", "hardness": 50.0, "resistance": 3600000.0, "sounds": "minecraft:iron_block"},
    "fluid_selector": {"template": "minecraft:iron_block", "hardness": 50.0, "resistance": 3600000.0, "sounds": "minecraft:iron_block"},
    "nitrogen_extractor": {"template": "minecraft:iron_block", "hardness": 3.5, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "engineering_table": {"template": "minecraft:crafting_table", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block"},
    "flare": {"template": "minecraft:torch", "hardness": 0.0, "resistance": 0.0, "sounds": "minecraft:stone", "light": 15, "occludes": False, "item": False},
    "power_core": {"template": "minecraft:iron_block", "hardness": 4.0, "resistance": 10.0, "sounds": "minecraft:iron_block", "light": 11, "requires_tool": True, "occludes": False},
    "proto": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "pipe_fluid": {"template": "minecraft:glass", "hardness": 1.5, "resistance": 3.0, "sounds": "minecraft:iron_block", "occludes": False},
    "pipe_energy": {"template": "minecraft:glass", "hardness": 1.5, "resistance": 3.0, "sounds": "minecraft:iron_block", "occludes": False},
    "buffer": {"template": "minecraft:oak_planks", "hardness": 2.5, "resistance": 5.0, "sounds": "minecraft:oak_planks"},
    "isolator": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "hardened_gravel": {"template": "minecraft:gravel", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:gravel"},
    "hardened_sand": {"template": "minecraft:sand", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:sand"},
    "hardened_red_sand": {"template": "minecraft:red_sand", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:red_sand"},
    "coagulated_water": {"template": "minecraft:blue_ice", "hardness": 1.5, "resistance": 3.0, "sounds": "minecraft:glass", "occludes": False},
    "coagulated_lava": {"template": "minecraft:magma_block", "hardness": 2.0, "resistance": 4.0, "sounds": "minecraft:stone", "light": 12, "occludes": False},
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

# Vanilla-compatible mining tags matching upstream data/minecraft/tags/block/mineable/*.json
MINEABLE_PICKAXE: list[str] = [
    f"{NS}:{b}" for b in (
        "machine_base", "water_block", "planter", "ignition_plate", "fluid_void",
        "light_field", "extractor", "void_container", "fabricator", "soaryn_box",
        "charger", "valve", "item_io", "hydro_pump", "illumination_field",
        "hover_pylon", "collector", "item_selector", "fluid_selector",
        "nitrogen_extractor", "engineering_table", "flare", "power_core", "proto",
        "pipe_fluid", "pipe_energy", "buffer", "isolator", "hardened_gravel",
        "hardened_sand", "hardened_red_sand", "coagulated_water", "coagulated_lava",
        "mekanical_condenser", "mekanical_evaporator",
    )
]
MINEABLE_AXE: list[str] = [f"{NS}:stake"]
MINEABLE_SHOVEL: list[str] = [
    f"{NS}:hardened_gravel",
    f"{NS}:hardened_sand",
    f"{NS}:hardened_red_sand",
]

# Clean-room vanilla-compatible recipes under data/xycraft_machines/recipe/ (flat string schema)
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
    "void_container": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["I I", "IOI", "BBB"],
        "key": {
            "I": "minecraft:iron_nugget",
            "O": "minecraft:obsidian",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:void_container", "count": 1},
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
    "fabricator": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["RCR", "IBI", "RHR"],
        "key": {
            "R": "minecraft:redstone",
            "C": "minecraft:crafting_table",
            "I": "minecraft:iron_ingot",
            "B": f"{NS}:machine_base",
            "H": "minecraft:chest",
        },
        "result": {"id": f"{NS}:fabricator", "count": 1},
    },
    "charger": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IRI", "P P", "IRI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "R": "minecraft:redstone",
            "P": f"{NS}:port_energy",
        },
        "result": {"id": f"{NS}:charger", "count": 1},
    },
    "soaryn_box": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["ICI", "P P", "ICI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "C": "minecraft:chest",
            "P": f"{NS}:port_item",
        },
        "result": {"id": f"{NS}:soaryn_box", "count": 2},
    },
    "isolator": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["I I", "IPI", "GBG"],
        "key": {
            "I": "minecraft:iron_ingot",
            "P": f"{NS}:port_energy",
            "G": "minecraft:glass",
            "B": f"{NS}:machine_base",
        },
        "result": {"id": f"{NS}:isolator", "count": 1},
    },
    "mekanical_condenser": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IFI", "IGI", "ICI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "F": f"{NS}:port_fluid",
            "G": "minecraft:glass",
            "C": f"{NS}:port_chemical",
        },
        "result": {"id": f"{NS}:mekanical_condenser", "count": 1},
    },
    "mekanical_evaporator": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["ICI", "IGI", "IFI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "C": f"{NS}:port_chemical",
            "G": "minecraft:glass",
            "F": f"{NS}:port_fluid",
        },
        "result": {"id": f"{NS}:mekanical_evaporator", "count": 1},
    },
    "mekanical_condenser_shift": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": [f"{NS}:mekanical_condenser"],
        "result": {"id": f"{NS}:mekanical_evaporator", "count": 1},
    },
    "mekanical_evaporator_shift": {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": [f"{NS}:mekanical_evaporator"],
        "result": {"id": f"{NS}:mekanical_condenser", "count": 1},
    },
    "pipe_energy": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["CPC", "CGC", "CPC"],
        "key": {
            "C": "minecraft:copper_ingot",
            "P": f"{NS}:port_energy",
            "G": "minecraft:glass",
        },
        "result": {"id": f"{NS}:pipe_energy", "count": 6},
    },
    "pipe_fluid": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["CPC", "CGC", "CPC"],
        "key": {
            "C": "minecraft:iron_ingot",
            "P": f"{NS}:port_fluid",
            "G": "minecraft:glass",
        },
        "result": {"id": f"{NS}:pipe_fluid", "count": 6},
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
    "hover_pack": {
        "type": "minecraft:crafting_shaped",
        "category": "equipment",
        "pattern": ["I I", "IRI", "BGB"],
        "key": {
            "I": "minecraft:iron_ingot",
            "R": "minecraft:redstone",
            "B": "minecraft:blaze_rod",
            "G": "minecraft:diamond",
        },
        "result": {"id": f"{NS}:hover_pack", "count": 1},
    },
    "foil": {
        "type": "minecraft:crafting_shaped",
        "category": "equipment",
        "pattern": ["INI", "IGI", "INI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "N": "minecraft:iron_nugget",
            "G": "minecraft:glass",
        },
        "result": {"id": f"{NS}:foil", "count": 4},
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
    "sticky_piston_resin": {
        "type": "minecraft:crafting_shaped",
        "category": "redstone",
        "pattern": ["R", "P"],
        "key": {"R": f"{NS}:resin_ball", "P": "minecraft:piston"},
        "result": {"id": "minecraft:sticky_piston", "count": 1},
    },
    "lead_resin": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["SS ", "SR ", "  S"],
        "key": {"S": "minecraft:string", "R": f"{NS}:resin_ball"},
        "result": {"id": "minecraft:lead", "count": 2},
    },
    "gauntlet_perfected_smithing": {
        "type": "minecraft:smithing_transform",
        "template": "minecraft:netherite_upgrade_smithing_template",
        "base": f"{NS}:gauntlet_improved",
        "addition": "minecraft:netherite_ingot",
        "result": {"id": f"{NS}:gauntlet_perfected", "count": 1},
    },
}


# ---- Procedural PNG synthesis (zero upstream bytes) ----

def _png_chunk(tag: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)


def write_procedural_cloud_png(
    out_path: Path, low: tuple[int, int, int], high: tuple[int, int, int]
) -> None:
    """Write a clean-room 16x16 seamless crystalline-cloud RGBA PNG using stdlib only."""
    size = 16
    raw_rows = bytearray()
    for y in range(size):
        raw_rows.append(0)
        v = (y / size) * 2.0 * math.pi
        for x in range(size):
            u = (x / size) * 2.0 * math.pi
            w1 = math.sin(u + v) * 0.45
            w2 = math.cos(2.0 * u - v) * 0.35
            w3 = math.sin(u - 2.0 * v + 0.7) * 0.20
            t = max(0.0, min(1.0, 0.5 + 0.48 * (w1 + w2 + w3)))
            r = int(round(low[0] + (high[0] - low[0]) * t))
            g = int(round(low[1] + (high[1] - low[1]) * t))
            b = int(round(low[2] + (high[2] - low[2]) * t))
            raw_rows.extend((r, g, b, 255))

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw_rows), level=9)
    png = b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", idat) + _png_chunk(b"IEND", b"")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(png)


# ---- Clean-room MC 26.4.1 model helpers ----

def _all_faces(tex: str, cull: bool = True, uv: list[float] | None = None) -> dict:
    faces = {}
    for face in ("down", "up", "north", "south", "west", "east"):
        entry: dict = {"texture": tex}
        if cull:
            entry["cullface"] = face
        if uv is not None:
            entry["uv"] = uv
        faces[face] = entry
    return faces


def _cloud_element(lo: float = CLOUD_MIN, hi: float = CLOUD_MAX, cull: bool = True) -> dict:
    return {
        "from": [lo, lo, lo],
        "to": [hi, hi, hi],
        "shade": False,
        "faces": _all_faces("#cloud", cull=cull),
    }


def _cube_all(tex: str) -> dict:
    return {"parent": "minecraft:block/cube_all", "textures": {"all": tex}}


def _cloud_cube(cloud: str, all_tex: str) -> dict:
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {"cloud": f"{NS}:block/{cloud}", "tex": all_tex, "particle": all_tex},
        "elements": [
            _cloud_element(),
            {"from": [0, 0, 0], "to": [16, 16, 16], "faces": _all_faces("#tex", cull=True)},
        ],
    }


def _cloud_top_side_bottom(cloud: str, top: str, side: str, bottom: str) -> dict:
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "cloud": f"{NS}:block/{cloud}",
            "top": top,
            "side": side,
            "bottom": bottom,
            "particle": side,
        },
        "elements": [
            _cloud_element(),
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": {
                    "down": {"texture": "#bottom", "cullface": "down"},
                    "up": {"texture": "#top", "cullface": "up"},
                    "north": {"texture": "#side", "cullface": "north"},
                    "south": {"texture": "#side", "cullface": "south"},
                    "west": {"texture": "#side", "cullface": "west"},
                    "east": {"texture": "#side", "cullface": "east"},
                },
            },
        ],
    }


def _port_box(cloud: str, frame: str, port: str) -> dict:
    """Full machine casing with CloudFX interior and centered recessed port badge."""
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "cloud": f"{NS}:block/{cloud}",
            "frame": frame,
            "port": port,
            "particle": frame,
        },
        "elements": [
            _cloud_element(),
            {"from": [0, 0, 0], "to": [16, 16, 16], "faces": _all_faces("#frame", cull=True)},
            # Subtle raised front/side port collar for visual clarity
            {
                "from": [3, 3, -0.05],
                "to": [13, 13, 0.05],
                "faces": {"north": {"texture": "#port", "uv": [0, 0, 16, 16]}},
            },
            {
                "from": [3, 3, 15.95],
                "to": [13, 13, 16.05],
                "faces": {"south": {"texture": "#port", "uv": [0, 0, 16, 16]}},
            },
            {
                "from": [-0.05, 3, 3],
                "to": [0.05, 13, 13],
                "faces": {"west": {"texture": "#port", "uv": [0, 0, 16, 16]}},
            },
            {
                "from": [15.95, 3, 3],
                "to": [16.05, 13, 13],
                "faces": {"east": {"texture": "#port", "uv": [0, 0, 16, 16]}},
            },
        ],
    }


def build_block_models() -> dict[str, dict]:
    """Return clean-room MC 26.4.1 block models for all 37 declared blocks (plus powered variant)."""
    t = lambda p: f"{NS}:block/{p}"
    return {
        "machine_base": _cube_all(t("connected/machine_base_single")),
        "proto": _cube_all(t("proto")),
        "hardened_gravel": _cube_all(t("hardened_gravel")),
        "hardened_sand": _cube_all(t("hardened_sand")),
        "hardened_red_sand": _cube_all(t("hardened_red_sand")),
        "fluid_void": _cloud_cube("cloud_void", t("connected/fluid_void_single")),
        "light_field": _cloud_cube("cloud_blue", t("light_field")),
        "illumination_field": _cloud_cube("cloud_intense", t("illumination_field")),
        "water_block": _cloud_top_side_bottom("cloud_blue", t("fabricator_bottom"), t("water_block_side"), t("fabricator_bottom")),
        "fabricator": _cloud_top_side_bottom("cloud_blue", t("fabricator_top"), t("fabricator_side"), t("fabricator_bottom")),
        "planter": _cloud_top_side_bottom("cloud_blue", t("planter_top"), t("planter_side"), t("fabricator_bottom")),
        "ignition_plate": _cloud_top_side_bottom("cloud_blue", t("ignition_plate_top"), t("ignition_plate_side"), t("fabricator_bottom")),
        "ignition_plate_powered": _cloud_top_side_bottom("cloud_heat", t("ignition_plate_top_powered"), t("ignition_plate_side"), t("fabricator_bottom")),
        "engineering_table": _cloud_top_side_bottom("cloud_intense", t("engineering_table_top"), t("engineering_table_side"), t("engineering_table_bottom")),
        "valve": _port_box("cloud_blue", t("valve_side"), t("valve_port")),
        "item_io": _port_box("cloud_blue", t("valve_side"), t("item_io_port")),
        "charger": _port_box("cloud_blue", t("soaryn_box"), t("io_port_energy")),
        "soaryn_box": _port_box("cloud_blue", t("soaryn_box"), t("soaryn_box_io")),
        "item_selector": _port_box("cloud_blue", t("selector"), t("io_port_item")),
        "fluid_selector": _port_box("cloud_blue", t("selector"), t("io_port_fluid")),
        "isolator": _cloud_cube("cloud_intense", t("isolator")),
        "mekanical_condenser": _port_box("cloud_intense", t("mekanical_condenser"), t("io_port_chemical")),
        "mekanical_evaporator": _port_box("cloud_intense", t("mekanical_evaporator"), t("io_port_fluid")),
        "nitrogen_extractor": _port_box("cloud_blue", t("nitrogen_extractor"), t("io_port_fluid")),
        "void_container": _cloud_cube("cloud_void", t("connected/fluid_void_single")),
        "buffer": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "cloud": t("cloud_intense"),
                "top": t("buffer_top"),
                "bottom": t("buffer_bottom"),
                "north": t("buffer_side_n"),
                "south": t("buffer_side_s"),
                "east": t("buffer_side_e"),
                "west": t("buffer_side_w"),
                "particle": t("buffer_top"),
            },
            "elements": [
                _cloud_element(),
                {
                    "from": [0, 0, 0],
                    "to": [16, 16, 16],
                    "faces": {
                        "down": {"texture": "#bottom", "cullface": "down"},
                        "up": {"texture": "#top", "cullface": "up"},
                        "north": {"texture": "#north", "cullface": "north"},
                        "south": {"texture": "#south", "cullface": "south"},
                        "west": {"texture": "#west", "cullface": "west"},
                        "east": {"texture": "#east", "cullface": "east"},
                    },
                },
            ],
        },
        "collector": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "cloud": t("cloud_blue"),
                "body": t("collector"),
                "base": t("connected/machine_base_single"),
                "port": t("io_port_item"),
                "particle": t("collector"),
            },
            "elements": [
                {"from": [1, 0, 1], "to": [15, 4, 15], "faces": _all_faces("#base", cull=False)},
                {"from": [3.02, 4.02, 3.02], "to": [12.98, 12.98, 12.98], "shade": False, "faces": _all_faces("#cloud", cull=False)},
                {"from": [3, 4, 3], "to": [13, 13, 13], "faces": _all_faces("#body", cull=False)},
                {"from": [2, 13, 2], "to": [14, 16, 14], "faces": _all_faces("#port", cull=False)},
            ],
        },
        "extractor": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "cloud": t("cloud_blue"),
                "base": t("extractor_base"),
                "body": t("extractor"),
                "port": t("io_port_item"),
                "particle": t("extractor_base"),
            },
            "elements": [
                {"from": [0, 0, 0], "to": [16, 4, 16], "faces": _all_faces("#base", cull=False)},
                {"from": [4.02, 4.02, 4.02], "to": [11.98, 13.98, 11.98], "shade": False, "faces": _all_faces("#cloud", cull=False)},
                {"from": [4, 4, 4], "to": [12, 14, 12], "faces": _all_faces("#body", cull=False)},
                {"from": [2, 12, 2], "to": [14, 16, 14], "faces": _all_faces("#port", cull=False)},
            ],
        },
        "hover_pylon": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "cloud": t("cloud_intense"),
                "base": t("connected/machine_base_single"),
                "pylon": t("hover_pylon"),
                "particle": t("hover_pylon"),
            },
            "elements": [
                {"from": [2, 0, 2], "to": [14, 3, 14], "faces": _all_faces("#base", cull=False)},
                {"from": [5, 3, 5], "to": [11, 13, 11], "faces": _all_faces("#pylon", cull=False)},
                {"from": [5.5, 13, 5.5], "to": [10.5, 16, 10.5], "shade": False, "faces": _all_faces("#cloud", cull=False)},
            ],
        },
        "hydro_pump": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "cloud": t("cloud_blue"),
                "base": t("connected/machine_base_single"),
                "pump": t("hydro_pump_new"),
                "port": t("io_port_fluid"),
                "particle": t("hydro_pump_new"),
            },
            "elements": [
                {"from": [1, 0, 1], "to": [15, 4, 15], "faces": _all_faces("#base", cull=False)},
                {"from": [3.02, 4.02, 3.02], "to": [12.98, 12.98, 12.98], "shade": False, "faces": _all_faces("#cloud", cull=False)},
                {"from": [3, 4, 3], "to": [13, 13, 13], "faces": _all_faces("#pump", cull=False)},
                {"from": [4, 13, 4], "to": [12, 16, 12], "faces": _all_faces("#port", cull=False)},
            ],
        },
        "power_core": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "core": t("xynergy_core"),
                "frame": t("simple"),
                "particle": t("xynergy_core"),
            },
            "elements": [
                {"from": [2.5, 2.5, 2.5], "to": [13.5, 13.5, 13.5], "shade": False, "faces": _all_faces("#core", cull=False)},
                {"from": [1, 1, 1], "to": [3, 15, 3], "faces": _all_faces("#frame", cull=False)},
                {"from": [13, 1, 1], "to": [15, 15, 3], "faces": _all_faces("#frame", cull=False)},
                {"from": [1, 1, 13], "to": [3, 15, 15], "faces": _all_faces("#frame", cull=False)},
                {"from": [13, 1, 13], "to": [15, 15, 15], "faces": _all_faces("#frame", cull=False)},
            ],
        },
        "flare": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {"flare": t("flare"), "particle": t("flare")},
            "elements": [
                {"from": [5, 5, 5], "to": [11, 11, 11], "shade": False, "faces": _all_faces("#flare", cull=False)},
            ],
        },
        "stake": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "stake": t("stake/stake"),
                "rope": t("stake/rope"),
                "balloon": t("balloon"),
                "particle": t("stake/stake"),
            },
            "elements": [
                {"from": [7, 0, 7], "to": [9, 8, 9], "faces": _all_faces("#stake", cull=False)},
                {"from": [7.5, 8, 7.5], "to": [8.5, 10, 8.5], "faces": _all_faces("#rope", cull=False)},
                {"from": [4.5, 10, 4.5], "to": [11.5, 16, 11.5], "faces": _all_faces("#balloon", cull=False)},
            ],
        },
        "pipe_fluid": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "pipe": t("fluid_pipe_solid"),
                "flange": t("fluid_pipe"),
                "particle": t("fluid_pipe_solid"),
            },
            "elements": [
                {"from": [5, 5, 5], "to": [11, 11, 11], "faces": _all_faces("#pipe", cull=False)},
                {"from": [4, 4, 0], "to": [12, 12, 2], "faces": _all_faces("#flange", cull=False)},
                {"from": [4, 4, 14], "to": [12, 12, 16], "faces": _all_faces("#flange", cull=False)},
            ],
        },
        "pipe_energy": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "cloud": t("cloud_intense"),
                "pipe": t("energy_pipe_encased"),
                "flange": t("energy_pipe"),
                "particle": t("energy_pipe"),
            },
            "elements": [
                {"from": [5.02, 5.02, 5.02], "to": [10.98, 10.98, 10.98], "shade": False, "faces": _all_faces("#cloud", cull=False)},
                {"from": [5, 5, 5], "to": [11, 11, 11], "faces": _all_faces("#pipe", cull=False)},
                {"from": [4, 4, 0], "to": [12, 12, 2], "faces": _all_faces("#flange", cull=False)},
                {"from": [4, 4, 14], "to": [12, 12, 16], "faces": _all_faces("#flange", cull=False)},
            ],
        },
        "resin_block": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:translucent",
            "textures": {"tex": t("resin_block"), "particle": t("resin_block")},
            "elements": [
                {"from": [3, 3, 3], "to": [13, 13, 13], "faces": _all_faces("#tex", cull=False, uv=[3, 3, 13, 13])},
                {"from": [0, 0, 0], "to": [16, 16, 16], "faces": _all_faces("#tex", cull=True)},
            ],
        },
        "coagulated_water": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:translucent",
            "textures": {
                "tex": t("coagulated_water"),
                "inner": "minecraft:block/water_still",
                "particle": t("coagulated_water"),
            },
            "elements": [
                {"from": [3, 3, 3], "to": [13, 13, 13], "faces": _all_faces("#inner", cull=False, uv=[3, 3, 13, 13])},
                {"from": [0, 0, 0], "to": [16, 16, 16], "faces": _all_faces("#tex", cull=True)},
            ],
        },
        "coagulated_lava": {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:translucent",
            "textures": {
                "tex": t("coagulated_lava"),
                "inner": "minecraft:block/lava_still",
                "particle": t("coagulated_lava"),
            },
            "elements": [
                {"from": [3, 3, 3], "to": [13, 13, 13], "shade": False, "faces": _all_faces("#inner", cull=False, uv=[3, 3, 13, 13])},
                {"from": [0, 0, 0], "to": [16, 16, 16], "faces": _all_faces("#tex", cull=True)},
            ],
        },
    }


def _port_item_model(tex: str) -> dict:
    """Clean-room thin 3D port plate item model replacing neoforge:obj io_port/*."""
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {"port": tex, "particle": tex},
        "elements": [
            {"from": [2, 2, 6], "to": [14, 14, 10], "faces": _all_faces("#port", cull=False)},
        ],
    }


def build_item_model_overrides() -> dict[str, dict]:
    """Clean-room MC 26.4.1 item model overrides for the 10 custom-loader standalone items."""
    return {
        "foil": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/foil"}},
        "hover_pack": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/armor/hover_pack"}},
        "tablet": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/tablet"}},
        "gauntlet": {"parent": "minecraft:item/handheld", "textures": {"layer0": "minecraft:item/iron_pickaxe"}},
        "gauntlet_improved": {"parent": "minecraft:item/handheld", "textures": {"layer0": "minecraft:item/diamond_pickaxe"}},
        "gauntlet_perfected": {"parent": "minecraft:item/handheld", "textures": {"layer0": "minecraft:item/netherite_pickaxe"}},
        "port_item": _port_item_model(f"{NS}:block/io_port_item"),
        "port_fluid": _port_item_model(f"{NS}:block/io_port_fluid"),
        "port_energy": _port_item_model(f"{NS}:block/io_port_energy"),
        "port_chemical": _port_item_model(f"{NS}:block/io_port_chemical"),
    }


def clean_generated_dirs() -> None:
    for path in (
        MOD_DIR / "data",
        MOD_DIR / "assets",
    ):
        if path.exists():
            shutil.rmtree(path)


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
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "fluid" / f"{name}.json",
            {"sprite": "minecraft:block/water_still", "tint": tint},
        )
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


def write_tags() -> int:
    tags = {
        "pickaxe": MINEABLE_PICKAXE,
        "axe": MINEABLE_AXE,
        "shovel": MINEABLE_SHOVEL,
    }
    for name, values in tags.items():
        cc.write_json(
            MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / f"{name}.json",
            {"replace": False, "values": values},
        )
    return len(tags)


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


def write_clean_room_assets() -> tuple[int, int, int, int, int]:
    # 1. Procedural CloudFX textures
    for name, (low, high) in CLOUD_PALETTES.items():
        write_procedural_cloud_png(
            MOD_DIR / "assets" / NS / "textures" / "block" / f"{name}.png",
            low,
            high,
        )

    # 2. Clean-room blockstates (zero property mismatch against property-free templates)
    for name in BLOCKS:
        cc.write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{name}.json",
            {"variants": {"": {"model": f"{NS}:block/{name}"}}},
        )

    # 3. Clean-room MC 26.4.1 block models + atlas texture collector
    block_models = build_block_models()
    atlas_textures: set[str] = set()
    for name, doc in block_models.items():
        cc.write_json(MOD_DIR / "assets" / NS / "models" / "block" / f"{name}.json", doc)
        for val in (doc.get("textures") or {}).values():
            if isinstance(val, str) and val.startswith(f"{NS}:block/"):
                atlas_textures.add(val)

    # 4. Clean-room item model overrides (10 custom-loader standalone items)
    item_models = build_item_model_overrides()
    for name, doc in item_models.items():
        cc.write_json(MOD_DIR / "assets" / NS / "models" / "item" / f"{name}.json", doc)
        for val in (doc.get("textures") or {}).values():
            if isinstance(val, str) and val.startswith(f"{NS}:block/"):
                atlas_textures.add(val)

    # 5. Exact MC 26.4.1 items/*.json (36 block-items + 67 standalone items = 103 total)
    item_defs = 0
    for name, spec in BLOCKS.items():
        if not spec.get("item", True):
            continue
        cc.write_item_definition(MOD_DIR, NS, name, model_id=f"{NS}:block/{name}")
        item_defs += 1
    for name in ITEMS:
        cc.write_item_definition(MOD_DIR, NS, name, model_id=f"{NS}:item/{name}")
        item_defs += 1

    # 6. Complete assets/minecraft/atlases/blocks.json for all referenced xycraft_machines:block/* sprites
    sources = [{"type": "minecraft:single", "resource": r} for r in sorted(atlas_textures)]
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": sources},
    )
    return len(CLOUD_PALETTES), len(block_models), len(item_models), item_defs, len(sources)


def wire_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest and JAR_PATH.exists():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
        print(f"[ARR_USE_JAR] Wired external jar layer for {JAR_PATH.name}")
    elif "[[jar]]" in manifest:
        print("[ARR_USE_JAR] External jar layer already declared in horizon-mod.toml")
    else:
        print(f"[ARR_USE_JAR] Warning: source jar not found at {JAR_PATH}")


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    clean_generated_dirs()
    n_blocks = write_blocks()
    n_items = write_items()
    n_fluids = write_fluids()
    write_creative_tab()
    n_tags = write_tags()
    n_loot = write_loot_tables()
    n_recipes = write_recipes()
    n_clouds, n_bmodels, n_imodels, n_idefs, n_atlas = write_clean_room_assets()
    wire_use_jar()
    print(
        f"[ARR_USE_JAR] Generated clean-room Horizon 26.4.1 content: "
        f"blocks={n_blocks} items={n_items} fluids={n_fluids} tags={n_tags} "
        f"loot={n_loot} recipes={n_recipes} clouds={n_clouds} "
        f"block_models={n_bmodels} item_models={n_imodels} item_defs={n_idefs} atlas={n_atlas}"
    )


if __name__ == "__main__":
    main()
