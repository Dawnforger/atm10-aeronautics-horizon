#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registry declarations for Draconic Evolution.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Client-side assets come strictly from the player's verified local jar via [[jar]]
  in horizon-mod.toml (client-only take prefixes: assets/draconicevolution, assets/minecraft/atlases).
- Emits clean-room Horizon 26.4.1 declarations in mod/data/draconicevolution/horizon/
  (blocks, items, creative_tab) and minimal 26.4.1 item model pointer JSONs in
  mod/assets/draconicevolution/items/.
"""
from __future__ import annotations

import json
import os
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/Draconic-Evolution-1.21.1-3.1.4.633.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
HORIZON_HOME = PORT_DIR / ".work" / "horizon-home"
NS = "draconicevolution"
ASSET_POLICY = "ARR_USE_JAR"

# Real block IDs for Horizon 26.4.1 "sounds" property (never sound-group names like "metal"/"wood").
BLOCK_SPECS: dict[str, dict] = {
    # Ores & storage blocks
    "overworld_draconium_ore": {"template": "minecraft:diamond_ore", "hardness": 10.0, "resistance": 15.0, "sounds": "minecraft:stone", "requires_tool": True},
    "deepslate_draconium_ore": {"template": "minecraft:deepslate_diamond_ore", "hardness": 12.0, "resistance": 15.0, "sounds": "minecraft:deepslate", "requires_tool": True},
    "nether_draconium_ore": {"template": "minecraft:nether_quartz_ore", "hardness": 10.0, "resistance": 15.0, "sounds": "minecraft:netherrack", "requires_tool": True},
    "end_draconium_ore": {"template": "minecraft:end_stone", "hardness": 10.0, "resistance": 15.0, "sounds": "minecraft:end_stone", "requires_tool": True},
    "draconium_block": {"template": "minecraft:iron_block", "hardness": 10.0, "resistance": 30.0, "sounds": "minecraft:iron_block", "requires_tool": True},
    "awakened_draconium_block": {"template": "minecraft:netherite_block", "hardness": 20.0, "resistance": 1200.0, "sounds": "minecraft:netherite_block", "requires_tool": True},
    "infused_obsidian": {"template": "minecraft:obsidian", "hardness": 50.0, "resistance": 2000.0, "sounds": "minecraft:obsidian", "requires_tool": True},
    "chaos_crystal": {"template": "minecraft:amethyst_block", "hardness": 50.0, "resistance": 2000.0, "sounds": "minecraft:amethyst_block", "occludes": False, "light": 15},
    "chaos_crystal_part": {"template": "minecraft:amethyst_block", "item": False, "hardness": -1.0, "resistance": 3600000.0, "sounds": "minecraft:amethyst_block", "occludes": False, "light": 12},
    "comet_spawner": {"template": "minecraft:obsidian", "item": False, "hardness": -1.0, "resistance": 3600000.0, "sounds": "minecraft:stone"},
    # Fusion crafting
    "crafting_core": {"template": "minecraft:iron_block", "hardness": 8.0, "resistance": 30.0, "sounds": "minecraft:iron_block", "occludes": False},
    "basic_crafting_injector": {"template": "minecraft:iron_block", "hardness": 5.0, "resistance": 15.0, "sounds": "minecraft:iron_block", "occludes": False},
    "wyvern_crafting_injector": {"template": "minecraft:iron_block", "hardness": 8.0, "resistance": 20.0, "sounds": "minecraft:iron_block", "occludes": False},
    "awakened_crafting_injector": {"template": "minecraft:iron_block", "hardness": 10.0, "resistance": 30.0, "sounds": "minecraft:netherite_block", "occludes": False},
    "chaotic_crafting_injector": {"template": "minecraft:iron_block", "hardness": 15.0, "resistance": 100.0, "sounds": "minecraft:netherite_block", "occludes": False},
    # Energy Core & Pylon & Capacitors
    "energy_core": {"template": "minecraft:beacon", "hardness": 10.0, "resistance": 60.0, "sounds": "minecraft:glass", "occludes": False, "light": 15},
    "energy_core_stabilizer": {"template": "minecraft:iron_block", "hardness": 8.0, "resistance": 30.0, "sounds": "minecraft:iron_block", "occludes": False},
    "energy_pylon": {"template": "minecraft:iron_block", "hardness": 8.0, "resistance": 30.0, "sounds": "minecraft:iron_block", "occludes": False},
    "creative_op_capacitor": {"template": "minecraft:netherite_block", "hardness": 20.0, "resistance": 1200.0, "sounds": "minecraft:netherite_block"},
    "energy_transfuser": {"template": "minecraft:iron_block", "hardness": 6.0, "resistance": 20.0, "sounds": "minecraft:iron_block", "occludes": False},
    "generator": {"template": "minecraft:iron_block", "hardness": 5.0, "resistance": 15.0, "sounds": "minecraft:iron_block"},
    # Energy Crystal Network (3 tiers x 3 roles = 9 blocks)
    "basic_io_crystal": {"template": "minecraft:glass", "hardness": 3.0, "resistance": 10.0, "sounds": "minecraft:glass", "occludes": False, "light": 6},
    "basic_relay_crystal": {"template": "minecraft:glass", "hardness": 3.0, "resistance": 10.0, "sounds": "minecraft:glass", "occludes": False, "light": 6},
    "basic_wireless_crystal": {"template": "minecraft:glass", "hardness": 3.0, "resistance": 10.0, "sounds": "minecraft:glass", "occludes": False, "light": 8},
    "wyvern_io_crystal": {"template": "minecraft:glass", "hardness": 4.0, "resistance": 15.0, "sounds": "minecraft:amethyst_block", "occludes": False, "light": 9},
    "wyvern_relay_crystal": {"template": "minecraft:glass", "hardness": 4.0, "resistance": 15.0, "sounds": "minecraft:amethyst_block", "occludes": False, "light": 9},
    "wyvern_wireless_crystal": {"template": "minecraft:glass", "hardness": 4.0, "resistance": 15.0, "sounds": "minecraft:amethyst_block", "occludes": False, "light": 11},
    "draconic_io_crystal": {"template": "minecraft:glass", "hardness": 5.0, "resistance": 20.0, "sounds": "minecraft:amethyst_block", "occludes": False, "light": 12},
    "draconic_relay_crystal": {"template": "minecraft:glass", "hardness": 5.0, "resistance": 20.0, "sounds": "minecraft:amethyst_block", "occludes": False, "light": 12},
    "draconic_wireless_crystal": {"template": "minecraft:glass", "hardness": 5.0, "resistance": 20.0, "sounds": "minecraft:amethyst_block", "occludes": False, "light": 14},
    # Reactor multiblock
    "reactor_core": {"template": "minecraft:beacon", "hardness": 20.0, "resistance": 1200.0, "sounds": "minecraft:netherite_block", "occludes": False, "light": 15},
    "reactor_injector": {"template": "minecraft:iron_block", "hardness": 12.0, "resistance": 100.0, "sounds": "minecraft:iron_block", "occludes": False},
    "reactor_stabilizer": {"template": "minecraft:iron_block", "hardness": 12.0, "resistance": 100.0, "sounds": "minecraft:iron_block", "occludes": False},
    # Machines & utility blocks
    "celestial_manipulator": {"template": "minecraft:iron_block", "hardness": 6.0, "resistance": 20.0, "sounds": "minecraft:iron_block", "occludes": False},
    "disenchanter": {"template": "minecraft:enchanting_table", "hardness": 5.0, "resistance": 20.0, "sounds": "minecraft:stone", "occludes": False},
    "dislocation_inhibitor": {"template": "minecraft:iron_block", "hardness": 6.0, "resistance": 20.0, "sounds": "minecraft:iron_block"},
    "dislocator_pedestal": {"template": "minecraft:stone", "hardness": 4.0, "resistance": 12.0, "sounds": "minecraft:stone", "occludes": False},
    "dislocator_receptacle": {"template": "minecraft:obsidian", "hardness": 8.0, "resistance": 40.0, "sounds": "minecraft:obsidian"},
    "draconium_chest": {"template": "minecraft:iron_block", "hardness": 8.0, "resistance": 30.0, "sounds": "minecraft:iron_block", "occludes": False},
    "entity_detector": {"template": "minecraft:iron_block", "hardness": 4.0, "resistance": 15.0, "sounds": "minecraft:iron_block", "occludes": False},
    "entity_detector_advanced": {"template": "minecraft:iron_block", "hardness": 5.0, "resistance": 20.0, "sounds": "minecraft:iron_block", "occludes": False},
    "fluid_gate": {"template": "minecraft:iron_block", "hardness": 4.0, "resistance": 12.0, "sounds": "minecraft:iron_block"},
    "flux_gate": {"template": "minecraft:iron_block", "hardness": 4.0, "resistance": 12.0, "sounds": "minecraft:iron_block"},
    "grinder": {"template": "minecraft:iron_block", "hardness": 6.0, "resistance": 20.0, "sounds": "minecraft:iron_block"},
    "particle_generator": {"template": "minecraft:iron_block", "hardness": 3.0, "resistance": 10.0, "sounds": "minecraft:glass"},
    "placed_item": {"template": "minecraft:glass", "hardness": 0.5, "resistance": 1.0, "sounds": "minecraft:stone", "occludes": False},
    "portal": {"template": "minecraft:glass", "hardness": -1.0, "resistance": 3600000.0, "sounds": "minecraft:glass", "occludes": False, "light": 12},
    "potentiometer": {"template": "minecraft:iron_block", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:stone", "occludes": False},
    "rain_sensor": {"template": "minecraft:iron_block", "hardness": 2.0, "resistance": 6.0, "sounds": "minecraft:stone", "occludes": False},
    "stabilized_spawner": {"template": "minecraft:iron_block", "hardness": 8.0, "resistance": 30.0, "sounds": "minecraft:iron_block", "occludes": False},
    "structure_block": {"template": "minecraft:iron_block", "hardness": 5.0, "resistance": 20.0, "sounds": "minecraft:stone"},
}

# Non-block standalone items (62 items) + modular upgrades (71 items) = 133 items.
ITEM_SPECS: dict[str, dict] = {
    # Materials & components
    "draconium_dust": {"template": "minecraft:glowstone_dust"},
    "draconium_ingot": {"template": "minecraft:iron_ingot"},
    "draconium_nugget": {"template": "minecraft:iron_nugget"},
    "awakened_draconium_dust": {"template": "minecraft:glowstone_dust", "rarity": "rare"},
    "awakened_draconium_ingot": {"template": "minecraft:netherite_ingot", "rarity": "rare"},
    "awakened_draconium_nugget": {"template": "minecraft:gold_nugget", "rarity": "rare"},
    "dragon_heart": {"template": "minecraft:nether_star", "rarity": "epic"},
    "chaos_shard": {"template": "minecraft:nether_star", "rarity": "epic"},
    "large_chaos_frag": {"template": "minecraft:amethyst_shard", "rarity": "epic"},
    "medium_chaos_frag": {"template": "minecraft:amethyst_shard", "rarity": "rare"},
    "small_chaos_frag": {"template": "minecraft:amethyst_shard", "rarity": "uncommon"},
    "draconium_core": {"template": "minecraft:diamond_block", "rarity": "uncommon"},
    "wyvern_core": {"template": "minecraft:diamond_block", "rarity": "rare"},
    "awakened_core": {"template": "minecraft:nether_star", "rarity": "epic"},
    "chaotic_core": {"template": "minecraft:nether_star", "rarity": "epic"},
    "wyvern_energy_core": {"template": "minecraft:emerald_block", "rarity": "uncommon"},
    "draconic_energy_core": {"template": "minecraft:emerald_block", "rarity": "rare"},
    "chaotic_energy_core": {"template": "minecraft:emerald_block", "rarity": "epic"},
    "module_core": {"template": "minecraft:iron_ingot", "rarity": "uncommon"},
    "reactor_prt_focus_ring": {"template": "minecraft:iron_ingot", "rarity": "rare"},
    "reactor_prt_in_rotor": {"template": "minecraft:iron_ingot", "rarity": "rare"},
    "reactor_prt_out_rotor": {"template": "minecraft:iron_ingot", "rarity": "rare"},
    "reactor_prt_rotor_full": {"template": "minecraft:iron_ingot", "rarity": "epic"},
    "reactor_prt_stab_frame": {"template": "minecraft:iron_ingot", "rarity": "rare"},
    # Utilities & gadgets
    "info_tablet": {"template": "minecraft:book", "max_stack_size": 1},
    "crystal_binder": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "uncommon"},
    "magnet": {"template": "minecraft:compass", "max_stack_size": 1, "rarity": "uncommon"},
    "advanced_magnet": {"template": "minecraft:compass", "max_stack_size": 1, "rarity": "rare"},
    "mob_soul": {"template": "minecraft:ender_pearl", "max_stack_size": 16, "rarity": "rare"},
    "dislocator": {"template": "minecraft:ender_pearl", "max_stack_size": 1, "rarity": "uncommon"},
    "advanced_dislocator": {"template": "minecraft:ender_eye", "max_stack_size": 1, "rarity": "rare"},
    "p2p_dislocator": {"template": "minecraft:ender_eye", "max_stack_size": 1, "rarity": "uncommon"},
    "p2p_dislocator_unbound": {"template": "minecraft:ender_pearl", "max_stack_size": 1, "rarity": "uncommon"},
    "player_dislocator": {"template": "minecraft:ender_eye", "max_stack_size": 1, "rarity": "uncommon"},
    "player_dislocator_unbound": {"template": "minecraft:ender_pearl", "max_stack_size": 1, "rarity": "uncommon"},
    # Capacitors
    "wyvern_capacitor": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "uncommon"},
    "draconic_capacitor": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "chaotic_capacitor": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "epic"},
    "creative_capacitor": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "epic"},
    # Wyvern equipment
    "wyvern_pickaxe": {"template": "minecraft:netherite_pickaxe", "max_stack_size": 1, "rarity": "uncommon"},
    "wyvern_shovel": {"template": "minecraft:netherite_shovel", "max_stack_size": 1, "rarity": "uncommon"},
    "wyvern_axe": {"template": "minecraft:netherite_axe", "max_stack_size": 1, "rarity": "uncommon"},
    "wyvern_hoe": {"template": "minecraft:netherite_hoe", "max_stack_size": 1, "rarity": "uncommon"},
    "wyvern_sword": {"template": "minecraft:netherite_sword", "max_stack_size": 1, "rarity": "uncommon"},
    "wyvern_bow": {"template": "minecraft:bow", "max_stack_size": 1, "rarity": "uncommon"},
    "wyvern_chestpiece": {"template": "minecraft:netherite_chestplate", "max_stack_size": 1, "rarity": "uncommon"},
    # Draconic equipment
    "draconic_pickaxe": {"template": "minecraft:netherite_pickaxe", "max_stack_size": 1, "rarity": "rare"},
    "draconic_shovel": {"template": "minecraft:netherite_shovel", "max_stack_size": 1, "rarity": "rare"},
    "draconic_axe": {"template": "minecraft:netherite_axe", "max_stack_size": 1, "rarity": "rare"},
    "draconic_hoe": {"template": "minecraft:netherite_hoe", "max_stack_size": 1, "rarity": "rare"},
    "draconic_sword": {"template": "minecraft:netherite_sword", "max_stack_size": 1, "rarity": "rare"},
    "draconic_staff": {"template": "minecraft:netherite_pickaxe", "max_stack_size": 1, "rarity": "rare"},
    "draconic_bow": {"template": "minecraft:bow", "max_stack_size": 1, "rarity": "rare"},
    "draconic_chestpiece": {"template": "minecraft:netherite_chestplate", "max_stack_size": 1, "rarity": "rare"},
    # Chaotic equipment
    "chaotic_pickaxe": {"template": "minecraft:netherite_pickaxe", "max_stack_size": 1, "rarity": "epic"},
    "chaotic_shovel": {"template": "minecraft:netherite_shovel", "max_stack_size": 1, "rarity": "epic"},
    "chaotic_axe": {"template": "minecraft:netherite_axe", "max_stack_size": 1, "rarity": "epic"},
    "chaotic_hoe": {"template": "minecraft:netherite_hoe", "max_stack_size": 1, "rarity": "epic"},
    "chaotic_sword": {"template": "minecraft:netherite_sword", "max_stack_size": 1, "rarity": "epic"},
    "chaotic_staff": {"template": "minecraft:netherite_pickaxe", "max_stack_size": 1, "rarity": "epic"},
    "chaotic_bow": {"template": "minecraft:bow", "max_stack_size": 1, "rarity": "epic"},
    "chaotic_chestpiece": {"template": "minecraft:netherite_chestplate", "max_stack_size": 1, "rarity": "epic"},
}

MODULE_IDS = [
    # Draconium modules (6)
    "item_draconium_aoe", "item_draconium_auto_feed", "item_draconium_damage",
    "item_draconium_energy", "item_draconium_jump", "item_draconium_speed",
    # Wyvern modules (26)
    "item_wyvern_aoe", "item_wyvern_aqua_adapt", "item_wyvern_auto_feed",
    "item_wyvern_auto_fire", "item_wyvern_damage", "item_wyvern_ender_collection",
    "item_wyvern_energy", "item_wyvern_energy_link", "item_wyvern_flight",
    "item_wyvern_hill_step", "item_wyvern_jump", "item_wyvern_junk_filter",
    "item_wyvern_large_shield_capacity", "item_wyvern_mining_stability",
    "item_wyvern_night_vision", "item_wyvern_proj_accuracy", "item_wyvern_proj_damage",
    "item_wyvern_proj_grav_comp", "item_wyvern_proj_penetration",
    "item_wyvern_proj_velocity", "item_wyvern_shield_capacity",
    "item_wyvern_shield_control", "item_wyvern_shield_recovery", "item_wyvern_speed",
    "item_wyvern_tree_harvest", "item_wyvern_undying",
    # Draconic modules (21)
    "item_draconic_aoe", "item_draconic_auto_feed", "item_draconic_damage",
    "item_draconic_ender_collection", "item_draconic_energy", "item_draconic_energy_link",
    "item_draconic_flight", "item_draconic_jump", "item_draconic_large_shield_capacity",
    "item_draconic_proj_accuracy", "item_draconic_proj_anti_immune",
    "item_draconic_proj_damage", "item_draconic_proj_grav_comp",
    "item_draconic_proj_penetration", "item_draconic_proj_velocity",
    "item_draconic_shield_capacity", "item_draconic_shield_control",
    "item_draconic_shield_recovery", "item_draconic_speed",
    "item_draconic_tree_harvest", "item_draconic_undying",
    # Chaotic modules (18)
    "item_chaotic_aoe", "item_chaotic_damage", "item_chaotic_energy",
    "item_chaotic_energy_link", "item_chaotic_flight", "item_chaotic_jump",
    "item_chaotic_large_shield_capacity", "item_chaotic_proj_accuracy",
    "item_chaotic_proj_damage", "item_chaotic_proj_grav_comp",
    "item_chaotic_proj_penetration", "item_chaotic_proj_velocity",
    "item_chaotic_shield_capacity", "item_chaotic_shield_control",
    "item_chaotic_shield_recovery", "item_chaotic_speed",
    "item_chaotic_tree_harvest", "item_chaotic_undying",
]


def module_rarity(mod_id: str) -> str:
    if mod_id.startswith("item_chaotic_"):
        return "epic"
    if mod_id.startswith("item_draconic_"):
        return "rare"
    if mod_id.startswith("item_wyvern_"):
        return "uncommon"
    return "common"


def clean_generated_dirs() -> None:
    for sub in (MOD_DIR / "data", MOD_DIR / "assets"):
        if sub.exists():
            shutil.rmtree(sub)
        sub.mkdir(parents=True, exist_ok=True)


# Clean-room blockstate overrides for:
# (a) 13 blocks whose upstream blockstate uses properties/multipart absent from our template
#     (or contains invalid rotations like y=450, y=360, x=-90, y=-90), and
# (b) 18 blocks whose upstream blockstate points to draconicevolution:block/dummy.
# Every entry maps to a verified model without custom loaders or inverted boxes.
BLOCKSTATE_MODEL_OVERRIDES: dict[str, str] = {
    # 10 property-based upstream blockstates using valid jar models
    "awakened_crafting_injector": f"{NS}:block/crafting/crafting_injector_draconic",
    "basic_crafting_injector": f"{NS}:block/crafting/crafting_injector_draconium",
    "wyvern_crafting_injector": f"{NS}:block/crafting/crafting_injector_wyvern",
    "chaotic_crafting_injector": f"{NS}:block/crafting/crafting_injector_chaotic",
    "dislocator_receptacle": f"{NS}:block/dislocator_receptacle_inactive",
    "energy_pylon": f"{NS}:block/energy_pylon_input",
    "fluid_gate": f"{NS}:block/fluid_gate",
    "flux_gate": f"{NS}:block/flux_gate",
    "potentiometer": f"{NS}:block/potentiometer",
    "rain_sensor": f"{NS}:block/rain_sensor",
    # 3 multipart/inverted-box upstream blockstates using clean-room models
    "generator": f"{NS}:block/generator",
    "grinder": f"{NS}:block/grinder",
    "portal": f"{NS}:block/portal",
    # 18 dummy.json BER blocks using clean-room models
    "chaos_crystal": f"{NS}:block/chaos_crystal",
    "chaos_crystal_part": f"{NS}:block/chaos_crystal_part",
    "comet_spawner": f"{NS}:block/comet_spawner",
    "draconium_chest": f"{NS}:block/draconium_chest",
    "placed_item": f"{NS}:block/placed_item",
    "reactor_core": f"{NS}:block/reactor_core",
    "reactor_injector": f"{NS}:block/reactor_injector",
    "reactor_stabilizer": f"{NS}:block/reactor_stabilizer",
    "structure_block": f"{NS}:block/structure_block",
    "basic_io_crystal": f"{NS}:block/basic_io_crystal",
    "basic_relay_crystal": f"{NS}:block/basic_relay_crystal",
    "basic_wireless_crystal": f"{NS}:block/basic_wireless_crystal",
    "wyvern_io_crystal": f"{NS}:block/wyvern_io_crystal",
    "wyvern_relay_crystal": f"{NS}:block/wyvern_relay_crystal",
    "wyvern_wireless_crystal": f"{NS}:block/wyvern_wireless_crystal",
    "draconic_io_crystal": f"{NS}:block/draconic_io_crystal",
    "draconic_relay_crystal": f"{NS}:block/draconic_relay_crystal",
    "draconic_wireless_crystal": f"{NS}:block/draconic_wireless_crystal",
}

# Clean-room block models referencing ONLY verified 16x16 / 32x32 tile textures in [[jar]].
CLEAN_BLOCK_MODELS: dict[str, dict] = {
    "generator": {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {
            "top": f"{NS}:block/parts/machine_fan",
            "bottom": f"{NS}:block/parts/machine_frame",
            "side": f"{NS}:block/parts/machine_side",
        },
    },
    "grinder": {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {
            "top": f"{NS}:block/parts/machine_top",
            "bottom": f"{NS}:block/parts/black",
            "side": f"{NS}:block/parts/machine_frame",
        },
    },
    "portal": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": f"{NS}:block/portal"},
    },
    "chaos_crystal": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": f"{NS}:block/crafting/injector_core_chaotic"},
    },
    "chaos_crystal_part": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": f"{NS}:block/crafting/injector_core_chaotic"},
    },
    "comet_spawner": {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {
            "top": f"{NS}:block/stabilized_spawner",
            "bottom": f"{NS}:block/infused_obsidian",
            "side": f"{NS}:block/infused_obsidian",
        },
    },
    "draconium_chest": {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {
            "top": f"{NS}:block/draconium_block",
            "bottom": f"{NS}:block/draconium_block",
            "side": f"{NS}:block/parts/machine_frame",
        },
    },
    "placed_item": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": f"{NS}:block/parts/machine_frame"},
    },
    "reactor_core": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": f"{NS}:block/reactor/reactor_core_texture"},
    },
    "reactor_injector": {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {
            "top": f"{NS}:block/crafting/injector_core_draconic",
            "bottom": f"{NS}:block/parts/machine_frame",
            "side": f"{NS}:block/parts/machine_side",
        },
    },
    "reactor_stabilizer": {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {
            "top": f"{NS}:block/energy_core/stabilizer_sphere",
            "bottom": f"{NS}:block/parts/machine_frame",
            "side": f"{NS}:block/energy_core_stabilizer",
        },
    },
    "structure_block": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": f"{NS}:block/parts/machine_frame"},
    },
}

CRYSTAL_TIER_TEX = {
    "basic": f"{NS}:block/crafting/injector_core_draconium",
    "wyvern": f"{NS}:block/crafting/injector_core_wyvern",
    "draconic": f"{NS}:block/crafting/injector_core_draconic",
}
CRYSTAL_ROLE_CAP = {
    "io": f"{NS}:block/energy_core/energy_core_base",
    "relay": f"{NS}:block/crafting/injector_ring",
    "wireless": f"{NS}:block/energy_core/stabilizer_sphere",
}
for _tier, _side_tex in CRYSTAL_TIER_TEX.items():
    for _role, _cap_tex in CRYSTAL_ROLE_CAP.items():
        _cid = f"{_tier}_{_role}_crystal"
        CLEAN_BLOCK_MODELS[_cid] = {
            "parent": "minecraft:block/block",
            "textures": {
                "side": _side_tex,
                "cap": _cap_tex,
                "particle": _side_tex,
            },
            "elements": [
                {
                    "from": [4, 2, 4],
                    "to": [12, 14, 12],
                    "faces": {
                        "north": {"uv": [0, 0, 16, 16], "texture": "#side"},
                        "south": {"uv": [0, 0, 16, 16], "texture": "#side"},
                        "east": {"uv": [0, 0, 16, 16], "texture": "#side"},
                        "west": {"uv": [0, 0, 16, 16], "texture": "#side"},
                        "up": {"uv": [0, 0, 16, 16], "texture": "#cap"},
                        "down": {"uv": [0, 0, 16, 16], "texture": "#cap"},
                    },
                }
            ],
        }

# Clean-room item model overrides eliminating ALL 46 codechickenlib:class custom loaders
# plus pointing generator/grinder/chaos_crystal/portal/structure_block at clean block models.
CLEAN_ITEM_MODELS: dict[str, dict] = {
    # 13 block items replacing codechickenlib:class (9 crystals + chest + 3 reactor)
    **{
        bid: {"parent": f"{NS}:block/{bid}"}
        for bid in (
            "basic_io_crystal", "basic_relay_crystal", "basic_wireless_crystal",
            "wyvern_io_crystal", "wyvern_relay_crystal", "wyvern_wireless_crystal",
            "draconic_io_crystal", "draconic_relay_crystal", "draconic_wireless_crystal",
            "draconium_chest", "reactor_core", "reactor_injector", "reactor_stabilizer",
        )
    },
    # 5 block items replacing missing block parents / inverted models
    **{
        bid: {"parent": f"{NS}:block/{bid}"}
        for bid in ("chaos_crystal", "portal", "structure_block", "generator", "grinder")
    },
    # 17 handheld tools/weapons/staffs replacing codechickenlib:class (using verified jar PNGs)
    **{
        iid: {"parent": "minecraft:item/handheld", "textures": {"layer0": f"{NS}:item/tools/{iid}"}}
        for iid in (
            "wyvern_axe", "wyvern_hoe", "wyvern_pickaxe", "wyvern_shovel", "wyvern_sword",
            "draconic_axe", "draconic_hoe", "draconic_pickaxe", "draconic_shovel", "draconic_sword", "draconic_staff",
            "chaotic_axe", "chaotic_hoe", "chaotic_pickaxe", "chaotic_shovel", "chaotic_sword", "chaotic_staff",
        )
    },
    # 6 bows & chestpieces replacing codechickenlib:class (using verified jar PNGs)
    **{
        iid: {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/tools/{iid}"}}
        for iid in (
            "wyvern_bow", "wyvern_chestpiece",
            "draconic_bow", "draconic_chestpiece",
            "chaotic_bow", "chaotic_chestpiece",
        )
    },
    # 10 non-equipment items replacing codechickenlib:class (square 16x16 textures only)
    "chaos_shard": {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/nether_star"}},
    "large_chaos_frag": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:block/crafting/injector_core_chaotic"}},
    "medium_chaos_frag": {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/amethyst_shard"}},
    "small_chaos_frag": {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/echo_shard"}},
    "mob_soul": {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/ghast_tear"}},
    "reactor_prt_focus_ring": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:block/crafting/injector_ring"}},
    "reactor_prt_in_rotor": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:block/energy_core/stabilizer_sphere"}},
    "reactor_prt_out_rotor": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:block/energy_core/energy_core_base"}},
    "reactor_prt_rotor_full": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:block/reactor/reactor_core_texture"}},
    "reactor_prt_stab_frame": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:block/energy_core_stabilizer"}},
}

ORE_BLOCKS = {
    "overworld_draconium_ore",
    "deepslate_draconium_ore",
    "nether_draconium_ore",
    "end_draconium_ore",
}
NO_DROP_BLOCKS = {"chaos_crystal", "chaos_crystal_part", "comet_spawner", "portal"}


def write_blocks() -> int:
    count = 0
    for block_id, spec in sorted(BLOCK_SPECS.items()):
        props: dict = {
            "hardness": spec["hardness"],
            "explosion_resistance": spec["resistance"],
            "sounds": spec["sounds"],
        }
        if "requires_tool" in spec:
            props["requires_tool"] = spec["requires_tool"]
        if "occludes" in spec:
            props["occludes"] = spec["occludes"]
        if "light" in spec:
            props["light"] = spec["light"]
        decl = {
            "template": spec["template"],
            "item": spec.get("item", True),
            "properties": props,
        }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", decl)
        if decl["item"]:
            cc.write_item_definition(MOD_DIR, NS, block_id, f"{NS}:item/{block_id}")
        count += 1
    return count


def write_clean_asset_overrides() -> tuple[int, int, int]:
    for bid, model_ref in sorted(BLOCKSTATE_MODEL_OVERRIDES.items()):
        cc.write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": model_ref}}},
        )
    for bid, model_json in sorted(CLEAN_BLOCK_MODELS.items()):
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "block" / f"{bid}.json",
            model_json,
        )
    for iid, model_json in sorted(CLEAN_ITEM_MODELS.items()):
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{iid}.json",
            model_json,
        )
    return len(BLOCKSTATE_MODEL_OVERRIDES), len(CLEAN_BLOCK_MODELS), len(CLEAN_ITEM_MODELS)


def write_clean_loot_and_tags() -> int:
    count = 0
    pickaxe_blocks: list[str] = []
    diamond_blocks: list[str] = []
    for bid, spec in sorted(BLOCK_SPECS.items()):
        if bid in NO_DROP_BLOCKS:
            table: dict = {"type": "minecraft:block"}
        elif bid in ORE_BLOCKS:
            table = {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 4,
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:draconium_dust"}],
                    }
                ],
            }
        else:
            table = {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                    }
                ],
            }
        cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json", table)
        count += 1
        if spec.get("hardness", 0.0) >= 0.0 and spec.get("sounds") != "minecraft:glass":
            pickaxe_blocks.append(f"{NS}:{bid}")
        if spec.get("requires_tool"):
            diamond_blocks.append(f"{NS}:{bid}")

    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": pickaxe_blocks},
    )
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "needs_diamond_tool.json",
        {"replace": False, "values": diamond_blocks},
    )
    return count


def write_items() -> int:
    count = 0
    all_items = dict(ITEM_SPECS)
    for mid in MODULE_IDS:
        all_items[mid] = {"template": "minecraft:paper", "max_stack_size": 16, "rarity": module_rarity(mid)}
    for item_id, spec in sorted(all_items.items()):
        decl: dict = {"template": spec["template"]}
        if "max_stack_size" in spec:
            decl["max_stack_size"] = spec["max_stack_size"]
        if spec.get("rarity", "common") != "common":
            decl["rarity"] = spec["rarity"]
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json", decl)
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")
        count += 1
    return count


def write_creative_tab() -> None:
    items = [f"{NS}:{k}" for k, v in sorted(BLOCK_SPECS.items()) if v.get("item", True)]
    items += [f"{NS}:{k}" for k in sorted(ITEM_SPECS.keys())]
    items += [f"{NS}:{k}" for k in sorted(MODULE_IDS)]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": "Draconic Evolution",
            "icon": f"{NS}:draconic_chestpiece",
            "items": items,
        },
    )


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" in manifest and "draconicevolution" in manifest:
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar not found at {JAR_PATH}; skipping use-jar staging.")
        return
    os.environ["HORIZON_HOME"] = str(HORIZON_HOME)
    HORIZON_HOME.mkdir(parents=True, exist_ok=True)
    cc.stage_use_jar(
        MOD_DIR,
        JAR_PATH,
        take_prefixes=["assets/draconicevolution", "assets/minecraft/atlases"],
    )


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    clean_generated_dirs()
    ensure_use_jar()
    blocks = write_blocks()
    items = write_items()
    bs_ov, bm_ov, im_ov = write_clean_asset_overrides()
    loot_cnt = write_clean_loot_and_tags()
    write_creative_tab()
    print(
        f"[ARR_USE_JAR] Generated clean-room Horizon 26.4.1 declarations: "
        f"blocks={blocks} items={items} loot_tables={loot_cnt} "
        f"clean_overrides(bs={bs_ov}, block_models={bm_ov}, item_models={im_ov}) "
        f"(0 upstream binary assets copied)"
    )


if __name__ == "__main__":
    main()
