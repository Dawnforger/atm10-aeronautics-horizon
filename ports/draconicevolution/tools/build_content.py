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
    "generator": {"template": "minecraft:furnace", "hardness": 5.0, "resistance": 15.0, "sounds": "minecraft:iron_block"},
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
            "title": "itemGroup.draconicevolution",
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
    write_creative_tab()
    print(f"[ARR_USE_JAR] Generated clean-room Horizon 26.4.1 declarations: blocks={blocks} items={items} (0 upstream asset files copied)")


if __name__ == "__main__":
    main()
