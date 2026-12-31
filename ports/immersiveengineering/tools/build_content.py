#!/usr/bin/env python3
"""Standalone clean-room Horizon 26.4.1 content & pixel-art builder for Immersive Engineering.

Asset policy: CLEAN_ROOM_ORIGINAL
- Zero [[jar]] dependencies; NEVER opens, reads, traces, or copies any upstream jar.
- Synthesizes 100% original cohesive 16x16 industrial pixel art (treated wood, riveted steel,
  copper/brass coils, kiln brick, concrete) via scaffold/cleanroom_art.py.
- Reuses base material textures across multiblock parts, posts, fences, scaffolds, connectors,
  and machine frames for compact GPU atlas headroom.
- Preserves all 118 blocks (39 with exact state_properties/default_state/state_light),
  166 standalone items (284 total items), 28 damage types, 118 loot tables, and 1 creative tab.
"""
from __future__ import annotations

import itertools
import json
import shutil
import sys
from pathlib import Path
from typing import Any

from PIL import Image

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
HORIZON_DATA = MOD_DIR / "data" / "immersiveengineering" / "horizon"
ASSETS_DIR = MOD_DIR / "assets"
NS = "immersiveengineering"

# Clean-room block declarations: (id, template, hardness, resistance, sound_block_id, requires_tool, occludes)
BLOCKS: list[tuple[str, str, float, float, str, bool, bool]] = [
    # Ores & deepslate ores
    ("ore_aluminum", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("ore_lead", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("ore_nickel", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("ore_silver", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("ore_uranium", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_ore_aluminum", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("deepslate_ore_lead", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("deepslate_ore_nickel", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("deepslate_ore_silver", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("deepslate_ore_uranium", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    # Raw metal & storage blocks
    ("raw_block_aluminum", "minecraft:raw_iron_block", 5.0, 6.0, "minecraft:stone", True, True),
    ("raw_block_lead", "minecraft:raw_iron_block", 5.0, 6.0, "minecraft:stone", True, True),
    ("raw_block_nickel", "minecraft:raw_iron_block", 5.0, 6.0, "minecraft:stone", True, True),
    ("raw_block_silver", "minecraft:raw_iron_block", 5.0, 6.0, "minecraft:stone", True, True),
    ("raw_block_uranium", "minecraft:raw_iron_block", 5.0, 6.0, "minecraft:stone", True, True),
    ("storage_aluminum", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", True, True),
    ("storage_lead", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", True, True),
    ("storage_silver", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", True, True),
    ("storage_nickel", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", True, True),
    ("storage_uranium", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", True, True),
    ("storage_constantan", "minecraft:iron_block", 5.0, 6.0, "minecraft:copper_block", True, True),
    ("storage_electrum", "minecraft:iron_block", 5.0, 6.0, "minecraft:gold_block", True, True),
    ("storage_steel", "minecraft:iron_block", 5.0, 12.0, "minecraft:iron_block", True, True),
    # Sheetmetals
    ("sheetmetal_iron", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("sheetmetal_aluminum", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("sheetmetal_copper", "minecraft:copper_block", 3.0, 10.0, "minecraft:copper_block", True, True),
    ("sheetmetal_gold", "minecraft:gold_block", 3.0, 10.0, "minecraft:gold_block", True, True),
    ("sheetmetal_lead", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("sheetmetal_silver", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("sheetmetal_nickel", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("sheetmetal_uranium", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("sheetmetal_constantan", "minecraft:copper_block", 3.0, 10.0, "minecraft:copper_block", True, True),
    ("sheetmetal_electrum", "minecraft:gold_block", 3.0, 10.0, "minecraft:gold_block", True, True),
    ("sheetmetal_steel", "minecraft:iron_block", 3.0, 15.0, "minecraft:iron_block", True, True),
    # Bricks, concrete & treated wood
    ("cokebrick", "minecraft:bricks", 2.0, 6.0, "minecraft:bricks", True, True),
    ("blastbrick", "minecraft:bricks", 2.0, 6.0, "minecraft:bricks", True, True),
    ("blastbrick_reinforced", "minecraft:bricks", 4.0, 12.0, "minecraft:iron_block", True, True),
    ("alloybrick", "minecraft:bricks", 2.0, 6.0, "minecraft:bricks", True, True),
    ("coke", "minecraft:coal_block", 3.0, 6.0, "minecraft:stone", True, True),
    ("concrete", "minecraft:stone", 2.0, 12.0, "minecraft:stone", True, True),
    ("concrete_tile", "minecraft:stone", 2.0, 12.0, "minecraft:stone", True, True),
    ("concrete_brick", "minecraft:stone_bricks", 2.0, 12.0, "minecraft:stone_bricks", True, True),
    ("concrete_reinforced", "minecraft:obsidian", 5.0, 30.0, "minecraft:stone", True, True),
    ("concrete_leaded", "minecraft:obsidian", 4.0, 20.0, "minecraft:stone", True, True),
    ("hempcrete", "minecraft:stone", 1.5, 6.0, "minecraft:stone", True, True),
    ("clinker_brick", "minecraft:bricks", 2.0, 6.0, "minecraft:bricks", True, True),
    ("insulating_glass", "minecraft:glass", 1.0, 3.0, "minecraft:glass", False, False),
    ("duroplast", "minecraft:oak_planks", 2.0, 6.0, "minecraft:oak_planks", False, True),
    ("treated_wood_horizontal", "minecraft:oak_planks", 2.0, 5.0, "minecraft:oak_planks", False, True),
    ("treated_wood_vertical", "minecraft:oak_planks", 2.0, 5.0, "minecraft:oak_planks", False, True),
    ("treated_wood_packaged", "minecraft:oak_planks", 2.0, 5.0, "minecraft:oak_planks", False, True),
    ("treated_fence", "minecraft:oak_fence", 2.0, 5.0, "minecraft:oak_planks", False, False),
    ("treated_post", "minecraft:oak_fence", 2.0, 5.0, "minecraft:oak_planks", False, False),
    ("steel_fence", "minecraft:iron_bars", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("steel_post", "minecraft:iron_bars", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("alu_post", "minecraft:iron_bars", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("steel_scaffolding_standard", "minecraft:iron_bars", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("alu_scaffolding_standard", "minecraft:iron_bars", 3.0, 10.0, "minecraft:iron_block", True, False),
    # Engineering & coils
    ("basic_engineering", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("light_engineering", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("heavy_engineering", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("rs_engineering", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("coil_lv", "minecraft:copper_block", 3.0, 8.0, "minecraft:copper_block", True, True),
    ("coil_mv", "minecraft:gold_block", 3.0, 8.0, "minecraft:copper_block", True, True),
    ("coil_hv", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("radiator", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("generator", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    # Capacitors
    ("capacitor_lv", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("capacitor_mv", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("capacitor_hv", "minecraft:iron_block", 4.0, 12.0, "minecraft:iron_block", True, True),
    ("capacitor_creative", "minecraft:iron_block", 5.0, 3600000.0, "minecraft:iron_block", False, True),
    # Connectors & relays
    ("connector_lv", "minecraft:iron_block", 2.0, 6.0, "minecraft:copper_block", True, False),
    ("connector_lv_relay", "minecraft:iron_block", 2.0, 6.0, "minecraft:copper_block", True, False),
    ("connector_mv", "minecraft:iron_block", 2.0, 6.0, "minecraft:gold_block", True, False),
    ("connector_mv_relay", "minecraft:iron_block", 2.0, 6.0, "minecraft:gold_block", True, False),
    ("connector_hv", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("connector_hv_relay", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("connector_redstone", "minecraft:iron_block", 2.0, 6.0, "minecraft:stone", True, False),
    ("connector_structural", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    # Machine & multiblock controllers
    ("coke_oven", "minecraft:bricks", 3.0, 10.0, "minecraft:bricks", True, True),
    ("blast_furnace", "minecraft:bricks", 3.0, 10.0, "minecraft:bricks", True, True),
    ("advanced_blast_furnace", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("alloy_smelter", "minecraft:bricks", 3.0, 10.0, "minecraft:bricks", True, True),
    ("dynamo", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("diesel_generator", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("sample_drill", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("crusher", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("metal_press", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("arc_furnace", "minecraft:iron_block", 5.0, 20.0, "minecraft:iron_block", True, True),
    ("refinery", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("squeezer", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("fermenter", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("mixer", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("cloche", "minecraft:glass", 2.0, 6.0, "minecraft:glass", False, False),
    ("furnace_heater", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("blastfurnace_preheater", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("excavator", "minecraft:iron_block", 5.0, 20.0, "minecraft:iron_block", True, True),
    ("bottling_machine", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("sawmill", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("silo", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    ("tank", "minecraft:iron_block", 4.0, 15.0, "minecraft:iron_block", True, True),
    # Misc functional & deco
    ("crate", "minecraft:oak_planks", 2.0, 5.0, "minecraft:oak_planks", False, True),
    ("reinforced_crate", "minecraft:iron_block", 3.0, 12.0, "minecraft:iron_block", True, True),
    ("wooden_barrel", "minecraft:oak_planks", 2.0, 5.0, "minecraft:oak_planks", False, True),
    ("metal_barrel", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("conveyor_basic", "minecraft:iron_block", 1.5, 5.0, "minecraft:iron_block", False, False),
    ("fluid_pipe", "minecraft:iron_bars", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("fluid_pump", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("charging_station", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("workbench", "minecraft:oak_planks", 2.5, 5.0, "minecraft:oak_planks", False, False),
    ("craftingtable", "minecraft:crafting_table", 2.5, 5.0, "minecraft:oak_planks", False, False),
    ("lantern", "minecraft:lantern", 1.0, 3.0, "minecraft:iron_block", False, False),
    ("electric_lantern", "minecraft:iron_block", 1.0, 3.0, "minecraft:iron_block", False, False),
    ("floodlight", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", False, False),
    ("razor_wire", "minecraft:cobweb", 2.0, 4.0, "minecraft:iron_block", True, False),
    ("tesla_coil", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("lightning_rod", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("cushion", "minecraft:white_wool", 0.8, 0.8, "minecraft:white_wool", False, False),
]

ITEMS: list[tuple[str, str, int]] = [
    ("hammer", "minecraft:iron_pickaxe", 1),
    ("wirecutter", "minecraft:shears", 1),
    ("screwdriver", "minecraft:stick", 1),
    ("voltmeter", "minecraft:compass", 1),
    ("manual", "minecraft:book", 1),
    ("toolbox", "minecraft:bundle", 1),
    ("drill", "minecraft:diamond_pickaxe", 1),
    ("buzzsaw", "minecraft:iron_axe", 1),
    ("chemthrower", "minecraft:bow", 1),
    ("revolver", "minecraft:crossbow", 1),
    ("railgun", "minecraft:crossbow", 1),
    ("skyhook", "minecraft:fishing_rod", 1),
    ("shield", "minecraft:shield", 1),
    ("glider", "minecraft:elytra", 1),
    ("survey_tools", "minecraft:compass", 1),
    ("rockcutter", "minecraft:iron_pickaxe", 1),
    ("jerrycan", "minecraft:bucket", 1),
    ("speedloader", "minecraft:iron_ingot", 1),
    ("wirecoil_copper", "minecraft:copper_ingot", 64),
    ("wirecoil_copper_ins", "minecraft:copper_ingot", 64),
    ("wirecoil_electrum", "minecraft:gold_ingot", 64),
    ("wirecoil_electrum_ins", "minecraft:gold_ingot", 64),
    ("wirecoil_steel", "minecraft:iron_ingot", 64),
    ("wirecoil_structure_rope", "minecraft:string", 64),
    ("wirecoil_structure_steel", "minecraft:iron_ingot", 64),
    ("wirecoil_redstone", "minecraft:redstone", 64),
    ("ingot_aluminum", "minecraft:iron_ingot", 64),
    ("ingot_lead", "minecraft:iron_ingot", 64),
    ("ingot_silver", "minecraft:iron_ingot", 64),
    ("ingot_nickel", "minecraft:iron_ingot", 64),
    ("ingot_uranium", "minecraft:iron_ingot", 64),
    ("ingot_constantan", "minecraft:copper_ingot", 64),
    ("ingot_electrum", "minecraft:gold_ingot", 64),
    ("ingot_steel", "minecraft:iron_ingot", 64),
    ("ingot_hop_graphite", "minecraft:iron_ingot", 64),
    ("raw_aluminum", "minecraft:raw_iron", 64),
    ("raw_lead", "minecraft:raw_iron", 64),
    ("raw_silver", "minecraft:raw_iron", 64),
    ("raw_nickel", "minecraft:raw_iron", 64),
    ("raw_uranium", "minecraft:raw_iron", 64),
    ("nugget_aluminum", "minecraft:iron_nugget", 64),
    ("nugget_lead", "minecraft:iron_nugget", 64),
    ("nugget_silver", "minecraft:iron_nugget", 64),
    ("nugget_nickel", "minecraft:iron_nugget", 64),
    ("nugget_uranium", "minecraft:iron_nugget", 64),
    ("nugget_constantan", "minecraft:iron_nugget", 64),
    ("nugget_electrum", "minecraft:gold_nugget", 64),
    ("nugget_steel", "minecraft:iron_nugget", 64),
    ("nugget_copper", "minecraft:iron_nugget", 64),
    ("nugget_netherite", "minecraft:iron_nugget", 64),
    ("plate_iron", "minecraft:iron_ingot", 64),
    ("plate_copper", "minecraft:copper_ingot", 64),
    ("plate_gold", "minecraft:gold_ingot", 64),
    ("plate_aluminum", "minecraft:iron_ingot", 64),
    ("plate_lead", "minecraft:iron_ingot", 64),
    ("plate_silver", "minecraft:iron_ingot", 64),
    ("plate_nickel", "minecraft:iron_ingot", 64),
    ("plate_uranium", "minecraft:iron_ingot", 64),
    ("plate_constantan", "minecraft:copper_ingot", 64),
    ("plate_electrum", "minecraft:gold_ingot", 64),
    ("plate_steel", "minecraft:iron_ingot", 64),
    ("plate_duroplast", "minecraft:paper", 64),
    ("plate_hop_graphite", "minecraft:iron_ingot", 64),
    ("dust_iron", "minecraft:glowstone_dust", 64),
    ("dust_copper", "minecraft:glowstone_dust", 64),
    ("dust_gold", "minecraft:glowstone_dust", 64),
    ("dust_aluminum", "minecraft:glowstone_dust", 64),
    ("dust_lead", "minecraft:glowstone_dust", 64),
    ("dust_silver", "minecraft:glowstone_dust", 64),
    ("dust_nickel", "minecraft:glowstone_dust", 64),
    ("dust_uranium", "minecraft:glowstone_dust", 64),
    ("dust_constantan", "minecraft:glowstone_dust", 64),
    ("dust_electrum", "minecraft:glowstone_dust", 64),
    ("dust_steel", "minecraft:glowstone_dust", 64),
    ("dust_coke", "minecraft:gunpowder", 64),
    ("dust_hop_graphite", "minecraft:gunpowder", 64),
    ("dust_sulfur", "minecraft:glowstone_dust", 64),
    ("dust_saltpeter", "minecraft:sugar", 64),
    ("dust_wood", "minecraft:sugar", 64),
    ("wire_copper", "minecraft:string", 64),
    ("wire_electrum", "minecraft:string", 64),
    ("wire_aluminum", "minecraft:string", 64),
    ("wire_steel", "minecraft:string", 64),
    ("wire_lead", "minecraft:string", 64),
    ("stick_treated", "minecraft:stick", 64),
    ("stick_iron", "minecraft:stick", 64),
    ("stick_steel", "minecraft:stick", 64),
    ("stick_aluminum", "minecraft:stick", 64),
    ("stick_netherite", "minecraft:stick", 64),
    ("coal_coke", "minecraft:coal", 64),
    ("slag", "minecraft:clay_ball", 64),
    ("fertilizer", "minecraft:bone_meal", 64),
    ("seed", "minecraft:wheat_seeds", 64),
    ("hemp_fiber", "minecraft:string", 64),
    ("hemp_fabric", "minecraft:paper", 64),
    ("ersatz_leather", "minecraft:leather", 64),
    ("wooden_grip", "minecraft:stick", 64),
    ("component_iron", "minecraft:iron_ingot", 64),
    ("component_steel", "minecraft:iron_ingot", 64),
    ("component_electronic", "minecraft:redstone", 64),
    ("component_electronic_adv", "minecraft:redstone", 64),
    ("electron_tube", "minecraft:glass_bottle", 64),
    ("circuit_board", "minecraft:paper", 64),
    ("logic_circuit", "minecraft:paper", 64),
    ("light_bulb", "minecraft:glowstone_dust", 64),
    ("graphite_electrode", "minecraft:stick", 1),
    ("drillhead_iron", "minecraft:iron_pickaxe", 1),
    ("drillhead_steel", "minecraft:diamond_pickaxe", 1),
    ("sawblade", "minecraft:iron_ingot", 1),
    ("grindingdisk", "minecraft:iron_ingot", 1),
    ("waterwheel_segment", "minecraft:oak_planks", 64),
    ("windmill_blade", "minecraft:oak_planks", 64),
    ("windmill_sail", "minecraft:white_wool", 64),
    ("blueprint", "minecraft:paper", 1),
    ("mold_plate", "minecraft:iron_ingot", 1),
    ("mold_gear", "minecraft:iron_ingot", 1),
    ("mold_rod", "minecraft:iron_ingot", 1),
    ("mold_bullet_casing", "minecraft:iron_ingot", 1),
    ("mold_wire", "minecraft:iron_ingot", 1),
    ("mold_packing_4", "minecraft:iron_ingot", 1),
    ("mold_packing_9", "minecraft:iron_ingot", 1),
    ("mold_unpacking", "minecraft:iron_ingot", 1),
    ("gunpart_barrel", "minecraft:iron_ingot", 64),
    ("gunpart_drum", "minecraft:iron_ingot", 64),
    ("gunpart_hammer", "minecraft:iron_ingot", 64),
    ("empty_casing", "minecraft:gold_nugget", 64),
    ("empty_shell", "minecraft:copper_ingot", 64),
    ("bullet_casull", "minecraft:iron_nugget", 64),
    ("bullet_armor_piercing", "minecraft:iron_nugget", 64),
    ("bullet_buckshot", "minecraft:iron_nugget", 64),
    ("bullet_silver", "minecraft:iron_nugget", 64),
    ("bullet_dragons_breath", "minecraft:iron_nugget", 64),
    ("bullet_homing", "minecraft:iron_nugget", 64),
    ("bullet_wolfpack", "minecraft:iron_nugget", 64),
    ("bullet_he", "minecraft:iron_nugget", 64),
    ("bullet_flare", "minecraft:iron_nugget", 64),
    ("bullet_firework", "minecraft:iron_nugget", 64),
    ("bullet_potion", "minecraft:iron_nugget", 64),
    ("creosote_bucket", "minecraft:bucket", 1),
    ("plantoil_bucket", "minecraft:bucket", 1),
    ("ethanol_bucket", "minecraft:bucket", 1),
    ("biodiesel_bucket", "minecraft:bucket", 1),
    ("high_power_biodiesel_bucket", "minecraft:bucket", 1),
    ("concrete_bucket", "minecraft:bucket", 1),
    ("herbicide_bucket", "minecraft:bucket", 1),
    ("redstone_acid_bucket", "minecraft:bucket", 1),
    ("acetaldehyde_bucket", "minecraft:bucket", 1),
    ("phenolic_resin_bucket", "minecraft:bucket", 1),
    ("armor_steel_helmet", "minecraft:iron_helmet", 1),
    ("armor_steel_chestplate", "minecraft:iron_chestplate", 1),
    ("armor_steel_leggings", "minecraft:iron_leggings", 1),
    ("armor_steel_boots", "minecraft:iron_boots", 1),
    ("armor_faraday_helmet", "minecraft:chainmail_helmet", 1),
    ("armor_faraday_chestplate", "minecraft:chainmail_chestplate", 1),
    ("armor_faraday_leggings", "minecraft:chainmail_leggings", 1),
    ("armor_faraday_boots", "minecraft:chainmail_boots", 1),
    ("faraday_suit_head", "minecraft:chainmail_helmet", 1),
    ("faraday_suit_chest", "minecraft:chainmail_chestplate", 1),
    ("faraday_suit_legs", "minecraft:chainmail_leggings", 1),
    ("faraday_suit_feet", "minecraft:chainmail_boots", 1),
    ("earmuffs", "minecraft:leather_helmet", 1),
    ("pickaxe_steel", "minecraft:iron_pickaxe", 1),
    ("shovel_steel", "minecraft:iron_shovel", 1),
    ("axe_steel", "minecraft:iron_axe", 1),
    ("hoe_steel", "minecraft:iron_hoe", 1),
    ("sword_steel", "minecraft:iron_sword", 1),
]

DAMAGE_TYPES: list[tuple[str, str]] = [
    ("acid", "ieAcid"),
    ("crushed", "ieCrushed"),
    ("railgun", "ieRailgun"),
    ("railgun_turret", "ieRailgun.turret"),
    ("razor_shock", "ieRazorShock"),
    ("razor_wire", "ieRazorWire"),
    ("revolver_armorpiercing", "ieRevolver_armorPiercing"),
    ("revolver_armorpiercing_turret", "ieRevolver_armorPiercing.turret"),
    ("revolver_buckshot", "ieRevolver_buckshot"),
    ("revolver_buckshot_turret", "ieRevolver_buckshot.turret"),
    ("revolver_casull", "ieRevolver_casull"),
    ("revolver_casull_turret", "ieRevolver_casull.turret"),
    ("revolver_dragonsbreath", "ieRevolver_dragonsbreath"),
    ("revolver_dragonsbreath_turret", "ieRevolver_dragonsbreath.turret"),
    ("revolver_homing", "ieRevolver_homing"),
    ("revolver_homing_turret", "ieRevolver_homing.turret"),
    ("revolver_potion", "ieRevolver_potion"),
    ("revolver_potion_turret", "ieRevolver_potion.turret"),
    ("revolver_silver", "ieRevolver_silver"),
    ("revolver_silver_turret", "ieRevolver_silver.turret"),
    ("revolver_wolfpack", "ieRevolver_wolfpack"),
    ("revolver_wolfpack_turret", "ieRevolver_wolfpack.turret"),
    ("sawblade", "ieSawblade"),
    ("sawblade_turret", "ieSawblade.turret"),
    ("sawmill", "ieSawmill"),
    ("tesla", "ieTesla"),
    ("tesla_primary", "ieTeslaPrimary"),
    ("wire_shock", "ieWireShock"),
]

ORE_RAW_DROPS: dict[str, str] = {
    "ore_aluminum": f"{NS}:raw_aluminum",
    "ore_lead": f"{NS}:raw_lead",
    "ore_nickel": f"{NS}:raw_nickel",
    "ore_silver": f"{NS}:raw_silver",
    "ore_uranium": f"{NS}:raw_uranium",
    "deepslate_ore_aluminum": f"{NS}:raw_aluminum",
    "deepslate_ore_lead": f"{NS}:raw_lead",
    "deepslate_ore_nickel": f"{NS}:raw_nickel",
    "deepslate_ore_silver": f"{NS}:raw_silver",
    "deepslate_ore_uranium": f"{NS}:raw_uranium",
}

HORIZ = ["east", "north", "south", "west"]
ALL_6 = ["down", "east", "north", "south", "up", "west"]
VERT = ["down", "up"]


def _build_state_specs() -> dict[str, dict[str, Any]]:
    specs: dict[str, dict[str, Any]] = {}
    for bid, lvl in (("alloy_smelter", 13), ("blast_furnace", 13), ("coke_oven", 13)):
        specs[bid] = {
            "state_properties": {"active": {"type": "boolean"}, "facing": {"type": "enum", "values": HORIZ}},
            "default_state": {"active": "false", "facing": "north"},
            "state_light": {"properties": ["active"], "values": {"false": 0, "true": lvl}},
        }
    specs["furnace_heater"] = {
        "state_properties": {"active": {"type": "boolean"}, "facing": {"type": "enum", "values": ALL_6}},
        "default_state": {"active": "false", "facing": "north"},
        "state_light": {"properties": ["active"], "values": {"false": 0, "true": 12}},
    }
    specs["electric_lantern"] = {
        "state_properties": {"active": {"type": "boolean"}, "facing": {"type": "enum", "values": VERT}},
        "default_state": {"active": "false", "facing": "up"},
        "state_light": {"properties": ["active"], "values": {"false": 0, "true": 15}},
    }
    specs["floodlight"] = {
        "state_properties": {"active": {"type": "boolean"}, "facing": {"type": "enum", "values": ALL_6}},
        "default_state": {"active": "false", "facing": "north"},
        "state_light": {"properties": ["active"], "values": {"false": 0, "true": 15}},
    }
    for bid in (
        "arc_furnace", "bottling_machine", "crusher", "diesel_generator", "excavator",
        "fermenter", "metal_press", "mixer", "refinery", "sawmill", "squeezer",
    ):
        specs[bid] = {
            "state_properties": {"facing": {"type": "enum", "values": HORIZ}, "mirrored": {"type": "boolean"}},
            "default_state": {"facing": "north", "mirrored": "false"},
        }
    for bid in (
        "connector_hv", "connector_hv_relay", "connector_lv", "connector_lv_relay",
        "connector_mv", "connector_mv_relay", "connector_redstone", "connector_structural", "tesla_coil",
    ):
        specs[bid] = {
            "state_properties": {"facing": {"type": "enum", "values": ALL_6}},
            "default_state": {"facing": "north"},
        }
    for bid in (
        "advanced_blast_furnace", "blastfurnace_preheater", "charging_station", "cloche",
        "craftingtable", "dynamo", "lightning_rod", "razor_wire", "sample_drill",
        "silo", "tank", "workbench",
    ):
        specs[bid] = {
            "state_properties": {"facing": {"type": "enum", "values": HORIZ}},
            "default_state": {"facing": "north"},
        }
    specs["fluid_pump"] = {
        "state_properties": {"multiblockslave": {"type": "boolean"}},
        "default_state": {"multiblockslave": "false"},
    }
    return specs


STATE_SPECS = _build_state_specs()

# IE cohesive industrial palette
IE_COLORS: dict[str, tuple[int, int, int]] = {
    "aluminum": (200, 208, 218),
    "lead": (82, 88, 108),
    "nickel": (188, 184, 146),
    "silver": (206, 216, 226),
    "uranium": (106, 178, 62),
    "constantan": (188, 134, 88),
    "electrum": (222, 198, 86),
    "steel": (88, 96, 108),
    "iron": (176, 182, 188),
    "copper": (196, 108, 62),
    "gold": (228, 188, 58),
    "treated": (98, 62, 36),
    "brass": (206, 168, 74),
    "duroplast": (78, 52, 38),
    "concrete": (142, 140, 134),
    "coke_brick": (148, 92, 62),
    "blast_brick": (118, 62, 54),
    "alloy_brick": (166, 122, 74),
    "clinker": (136, 74, 58),
    "hempcrete": (174, 162, 132),
    "coke": (46, 46, 52),
    "redstone": (182, 42, 38),
}


def _tex_coil(seed: bytes, wire_rgb: tuple[int, int, int], core_rgb: tuple[int, int, int]) -> Image.Image:
    img = ca._block_metal(seed, core_rgb)
    px = img.load()
    for y in range(2, 14):
        for x in range(1, 15):
            if y % 2 == 0:
                mul = 1.12 if (x in (2, 3, 12, 13)) else 0.96
                px[x, y] = ca._tint(wire_rgb, mul + (ca._noise(seed, x, y) - 0.5) * 0.08)
            else:
                px[x, y] = ca._tint(wire_rgb, 0.58)
    for x in range(16):
        px[x, 0] = ca._tint(core_rgb, 0.62)
        px[x, 15] = ca._tint(core_rgb, 0.50)
    return img


def _tex_sheetmetal(seed: bytes, rgb: tuple[int, int, int]) -> Image.Image:
    img = ca._block_metal(seed, rgb)
    px = img.load()
    # Clean horizontal riveted seam across middle
    for x in range(1, 15):
        px[x, 7] = ca._tint(rgb, 0.62)
        px[x, 8] = ca._tint(rgb, 1.14)
    for rx in (2, 7, 13):
        px[rx, 2] = ca._tint(rgb, 0.48)
        px[rx, 13] = ca._tint(rgb, 0.48)
    return img


def _tex_raw_block(seed: bytes, rgb: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            cell = ca._noise(seed, (x + (y // 4)) // 3, y // 3)
            fine = (ca._noise(seed, x, y) - 0.5) * 0.16
            mul = 0.62 + cell * 0.58 + fine
            px[x, y] = ca._tint(rgb, mul)
    return img


def _tex_treated_wood(seed: bytes, vertical: bool = False, packaged: bool = False) -> Image.Image:
    img = ca._block_planks(seed, IE_COLORS["treated"])
    if vertical:
        img = img.rotate(90)
    if packaged:
        px = img.load()
        frame = ca._tint(IE_COLORS["treated"], 0.52)
        hi = ca._tint(IE_COLORS["treated"], 0.78)
        for i in range(16):
            px[i, 0] = px[i, 15] = px[0, i] = px[15, i] = frame
            px[i, 1] = px[i, 14] = px[1, i] = px[14, i] = hi
            if 1 <= i <= 14:
                px[i, i] = frame
                if i + 1 <= 14:
                    px[i, i + 1] = hi
    return img


def _tex_engineering(seed: bytes, body: tuple[int, int, int], accent: tuple[int, int, int], style: str) -> Image.Image:
    img = ca._block_metal(seed, body)
    px = img.load()
    dark = ca._tint(body, 0.42)
    # Recessed interior panel
    for y in range(2, 14):
        for x in range(2, 14):
            if style == "heavy":
                # Diagonal steel truss + brass hub
                if abs(x - y) <= 1 or abs(x + y - 15) <= 1:
                    px[x, y] = ca._tint(accent, 0.96)
                elif 5 <= x <= 10 and 5 <= y <= 10:
                    px[x, y] = dark
                else:
                    px[x, y] = ca._tint(body, 0.78 + (ca._noise(seed, x, y) - 0.5) * 0.08)
            elif style == "light":
                # Cross struts + copper center
                if x in (7, 8) or y in (7, 8):
                    px[x, y] = ca._tint(accent, 1.05)
                elif x in (3, 12) or y in (3, 12):
                    px[x, y] = ca._tint(body, 0.65)
                else:
                    px[x, y] = ca._tint(body, 0.88)
            elif style == "rs":
                # Redstone conduit frame + central diode
                if x in (3, 12) or y in (3, 12):
                    px[x, y] = ca._tint(accent, 1.1)
                elif 6 <= x <= 9 and 6 <= y <= 9:
                    px[x, y] = ca._tint((238, 62, 52), 1.05 if (x + y) % 2 == 0 else 0.78)
                else:
                    px[x, y] = dark
            elif style == "radiator":
                px[x, y] = ca._tint(body, 0.52 if y % 2 == 0 else 1.08)
            elif style == "generator":
                if 4 <= x <= 11 and 4 <= y <= 11:
                    px[x, y] = ca._tint(accent, 1.05 if (x + y) % 2 == 0 else 0.72)
                else:
                    px[x, y] = ca._tint(body, 0.84)
            else:
                # basic wood/iron frame
                if x in (2, 13) or y in (2, 13):
                    px[x, y] = ca._tint(accent, 0.88)
                else:
                    px[x, y] = ca._tint(IE_COLORS["treated"], 0.92 + (ca._noise(seed, x, y) - 0.5) * 0.12)
    return img


def _tex_kiln_front(seed: bytes, brick_rgb: tuple[int, int, int], active: bool, arched: bool = True) -> Image.Image:
    img = ca._block_bricks(seed, brick_rgb)
    px = img.load()
    for y in range(5, 15):
        for x in range(4, 12):
            if arched and y == 5 and x in (4, 11):
                continue
            if y in (5, 14) or x in (4, 11):
                px[x, y] = (42, 36, 36, 255)
            elif active:
                t = (y - 6) / 8.0
                if t > 0.55:
                    px[x, y] = (252, 206, 86, 255)
                elif t > 0.25:
                    px[x, y] = (238, 122, 34, 255)
                else:
                    px[x, y] = (172, 58, 28, 255)
            else:
                px[x, y] = (32, 26, 28, 255)
    return img


def _tex_capacitor(seed: bytes, body_rgb: tuple[int, int, int], accent_rgb: tuple[int, int, int]) -> Image.Image:
    img = ca._block_metal(seed, body_rgb)
    px = img.load()
    for y in range(3, 13):
        for x in range(3, 13):
            if y in (3, 12) or x in (3, 12):
                px[x, y] = ca._tint(accent_rgb, 0.85)
            elif y in (6, 7, 8, 9) and x in (5, 6, 9, 10):
                px[x, y] = ca._tint(accent_rgb, 1.2)
            else:
                px[x, y] = (38, 42, 48, 255)
    return img


def _tex_machine_front(seed: bytes, body: tuple[int, int, int], accent: tuple[int, int, int], active: bool = False) -> Image.Image:
    img = ca._block_machine(seed, accent)
    px = img.load()
    # Re-tint outer bezel toward IE steel/brass aesthetic
    for y in range(16):
        for x in range(16):
            if x < 2 or x > 13 or y < 2 or y > 13:
                px[x, y] = ca._tint(body, 0.72 if (x == 15 or y == 15) else 0.96)
    if active:
        for y in range(5, 10):
            for x in range(5, 11):
                px[x, y] = ca._tint((252, 186, 62), 1.0 if (x + y) % 2 == 0 else 0.82)
    return img


def _tex_conveyor(seed: bytes) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            if x in (0, 1, 14, 15):
                px[x, y] = ca._tint(IE_COLORS["steel"], 0.95 if x in (1, 14) else 0.65)
            elif (y + (0 if 4 <= x <= 11 else 1)) % 4 == 0:
                px[x, y] = (68, 70, 74, 255)
            else:
                px[x, y] = (38, 40, 44, 255)
    return img


def _tex_razor_wire(seed: bytes) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    hi = (212, 218, 224, 255)
    mid = (128, 134, 142, 255)
    dark = (68, 72, 80, 255)
    for i in range(16):
        px[i, i] = mid
        px[15 - i, i] = mid
        if i % 4 == 1:
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if 0 <= i + dx < 16 and 0 <= i + dy < 16:
                    px[i + dx, i + dy] = hi
                if 0 <= 15 - i + dx < 16 and 0 <= i + dy < 16:
                    px[15 - i + dx, i + dy] = dark
    return img


def generate_block_textures(tex_dir: Path) -> dict[str, int]:
    """Synthesize cohesive IE block PNGs with smart reuse across families."""
    def save(rel: str, img: Image.Image) -> None:
        ca.save_png(img, tex_dir / f"{rel}.png")

    # 1. Ores (10)
    for metal in ("aluminum", "lead", "nickel", "silver", "uranium"):
        col = IE_COLORS[metal]
        save(f"ore_{metal}", ca._block_ore(ca._hash_bytes(f"ie:ore:{metal}"), col))
        ds = ca._block_stone(ca._hash_bytes(f"ie:ds:{metal}"), (78, 80, 86))
        px = ds.load()
        seed = ca._hash_bytes(f"ie:dsore:{metal}")
        for i in range(6):
            cx = 2 + (seed[(i * 2 + 1) % len(seed)] % 12)
            cy = 2 + (seed[(i * 2 + 2) % len(seed)] % 12)
            for dx, dy in ((0, 0), (1, 0), (0, 1), (-1, 0)):
                x, y = cx + dx, cy + dy
                if 1 <= x <= 14 and 1 <= y <= 14:
                    px[x, y] = ca._tint(col, 1.24 if (dx, dy) == (0, 0) else 0.96)
        save(f"deepslate_ore_{metal}", ds)

    # 2. Raw blocks (5)
    for metal in ("aluminum", "lead", "nickel", "silver", "uranium"):
        save(f"raw_block_{metal}", _tex_raw_block(ca._hash_bytes(f"ie:raw:{metal}"), IE_COLORS[metal]))

    # 3. Storage blocks (8) & Sheetmetals (11)
    for metal in ("aluminum", "lead", "silver", "nickel", "uranium", "constantan", "electrum", "steel"):
        save(f"storage_{metal}", ca._block_metal(ca._hash_bytes(f"ie:st:{metal}"), IE_COLORS[metal]))
    for metal in ("iron", "aluminum", "copper", "gold", "lead", "silver", "nickel", "uranium", "constantan", "electrum", "steel"):
        save(f"sheetmetal_{metal}", _tex_sheetmetal(ca._hash_bytes(f"ie:sm:{metal}"), IE_COLORS[metal]))

    # 4. Bricks, concrete, treated wood, glass, duroplast, coke, cushion (18)
    save("cokebrick", ca._block_bricks(ca._hash_bytes("ie:cb"), IE_COLORS["coke_brick"]))
    save("blastbrick", ca._block_bricks(ca._hash_bytes("ie:bb"), IE_COLORS["blast_brick"]))
    bbr = ca._block_bricks(ca._hash_bytes("ie:bbr"), IE_COLORS["blast_brick"])
    p = bbr.load()
    for i in range(16):
        p[i, 0] = p[i, 15] = p[0, i] = p[15, i] = ca._tint(IE_COLORS["steel"], 0.88)
    save("blastbrick_reinforced", bbr)
    save("alloybrick", ca._block_bricks(ca._hash_bytes("ie:ab"), IE_COLORS["alloy_brick"]))
    save("clinker_brick", ca._block_bricks(ca._hash_bytes("ie:cl"), IE_COLORS["clinker"]))
    save("coke", ca._block_stone(ca._hash_bytes("ie:coke"), IE_COLORS["coke"]))
    save("concrete", ca._block_stone(ca._hash_bytes("ie:conc"), IE_COLORS["concrete"]))
    save("concrete_tile", ca._block_metal(ca._hash_bytes("ie:ctile"), IE_COLORS["concrete"]))
    save("concrete_brick", ca._block_bricks(ca._hash_bytes("ie:cbrick"), IE_COLORS["concrete"]))
    cr = ca._block_stone(ca._hash_bytes("ie:creinf"), (108, 108, 106))
    p = cr.load()
    for i in range(16):
        if i % 4 == 0:
            for j in range(16):
                p[i, j] = ca._tint(IE_COLORS["steel"], 0.72)
                p[j, i] = ca._tint(IE_COLORS["steel"], 0.72)
    save("concrete_reinforced", cr)
    save("concrete_leaded", ca._block_stone(ca._hash_bytes("ie:clead"), (96, 98, 112)))
    save("hempcrete", ca._block_stone(ca._hash_bytes("ie:hemp"), IE_COLORS["hempcrete"]))
    save("insulating_glass", ca._block_glass(ca._hash_bytes("ie:iglass"), (166, 212, 206)))
    save("duroplast", ca._block_stone(ca._hash_bytes("ie:duro"), IE_COLORS["duroplast"]))
    save("treated_wood_horizontal", _tex_treated_wood(ca._hash_bytes("ie:twh"), False, False))
    save("treated_wood_vertical", _tex_treated_wood(ca._hash_bytes("ie:twv"), True, False))
    save("treated_wood_packaged", _tex_treated_wood(ca._hash_bytes("ie:twp"), False, True))
    save("cushion", ca._block_wool(ca._hash_bytes("ie:cush"), (168, 66, 56)))

    # 5. Engineering & coils (9)
    save("basic_engineering", _tex_engineering(ca._hash_bytes("ie:eb"), IE_COLORS["treated"], IE_COLORS["iron"], "basic"))
    save("light_engineering", _tex_engineering(ca._hash_bytes("ie:el"), IE_COLORS["iron"], IE_COLORS["copper"], "light"))
    save("heavy_engineering", _tex_engineering(ca._hash_bytes("ie:eh"), IE_COLORS["steel"], IE_COLORS["brass"], "heavy"))
    save("rs_engineering", _tex_engineering(ca._hash_bytes("ie:ers"), IE_COLORS["steel"], IE_COLORS["redstone"], "rs"))
    save("coil_lv", _tex_coil(ca._hash_bytes("ie:clv"), IE_COLORS["copper"], IE_COLORS["iron"]))
    save("coil_mv", _tex_coil(ca._hash_bytes("ie:cmv"), IE_COLORS["electrum"], IE_COLORS["steel"]))
    save("coil_hv", _tex_coil(ca._hash_bytes("ie:chv"), (218, 222, 226), IE_COLORS["steel"]))
    save("radiator", _tex_engineering(ca._hash_bytes("ie:rad"), (152, 162, 168), IE_COLORS["steel"], "radiator"))
    save("generator", _tex_engineering(ca._hash_bytes("ie:gen"), IE_COLORS["steel"], IE_COLORS["copper"], "generator"))

    # 6. Capacitors (5 incl. shared cap top/bottom)
    save("capacitor_cap", _tex_sheetmetal(ca._hash_bytes("ie:ccap"), (68, 74, 82)))
    save("capacitor_lv", _tex_capacitor(ca._hash_bytes("ie:caplv"), IE_COLORS["treated"], IE_COLORS["copper"]))
    save("capacitor_mv", _tex_capacitor(ca._hash_bytes("ie:capmv"), IE_COLORS["steel"], IE_COLORS["electrum"]))
    save("capacitor_hv", _tex_capacitor(ca._hash_bytes("ie:caphv"), (62, 68, 78), (92, 186, 222)))
    save("capacitor_creative", _tex_capacitor(ca._hash_bytes("ie:capcr"), (58, 42, 76), (192, 92, 242)))

    # 7. Barrels, crates, lamps, conveyor, razor wire (10)
    save("barrel_wood_top", ca._block_metal(ca._hash_bytes("ie:bwt"), IE_COLORS["treated"]))
    save("barrel_metal_top", ca._block_metal(ca._hash_bytes("ie:bmt"), IE_COLORS["steel"]))
    save("lantern_off", _tex_capacitor(ca._hash_bytes("ie:loff"), IE_COLORS["steel"], (122, 118, 98)))
    save("lantern_on", _tex_capacitor(ca._hash_bytes("ie:lon"), IE_COLORS["steel"], (252, 218, 108)))
    save("conveyor_basic", _tex_conveyor(ca._hash_bytes("ie:conv")))
    save("razor_wire", _tex_razor_wire(ca._hash_bytes("ie:rw")))
    save("craftingtable", _tex_engineering(ca._hash_bytes("ie:ct"), IE_COLORS["treated"], IE_COLORS["brass"], "basic"))

    # 8. Machine & multiblock fronts (reusing brick/sheetmetal/engineering for sides & tops!)
    save("coke_oven_off", _tex_kiln_front(ca._hash_bytes("ie:co0"), IE_COLORS["coke_brick"], False))
    save("coke_oven_on", _tex_kiln_front(ca._hash_bytes("ie:co1"), IE_COLORS["coke_brick"], True))
    save("blast_furnace_off", _tex_kiln_front(ca._hash_bytes("ie:bf0"), IE_COLORS["blast_brick"], False))
    save("blast_furnace_on", _tex_kiln_front(ca._hash_bytes("ie:bf1"), IE_COLORS["blast_brick"], True))
    save("alloy_smelter_off", _tex_kiln_front(ca._hash_bytes("ie:as0"), IE_COLORS["alloy_brick"], False, arched=False))
    save("alloy_smelter_on", _tex_kiln_front(ca._hash_bytes("ie:as1"), IE_COLORS["alloy_brick"], True, arched=False))
    save("furnace_heater_off", _tex_machine_front(ca._hash_bytes("ie:fh0"), IE_COLORS["steel"], IE_COLORS["copper"], False))
    save("furnace_heater_on", _tex_machine_front(ca._hash_bytes("ie:fh1"), IE_COLORS["steel"], IE_COLORS["copper"], True))
    save("machine_crusher", _tex_machine_front(ca._hash_bytes("ie:cru"), IE_COLORS["steel"], IE_COLORS["brass"], False))
    save("machine_arc", _tex_machine_front(ca._hash_bytes("ie:arc"), (64, 66, 76), (92, 212, 242), True))
    save("machine_heavy", _tex_machine_front(ca._hash_bytes("ie:mhv"), IE_COLORS["steel"], IE_COLORS["copper"], False))
    save("machine_light", _tex_machine_front(ca._hash_bytes("ie:mlt"), IE_COLORS["iron"], IE_COLORS["electrum"], False))
    save("machine_fluid", _tex_machine_front(ca._hash_bytes("ie:mfl"), IE_COLORS["steel"], (78, 178, 168), False))

    return {"block_pngs": len(list(tex_dir.glob("*.png")))}


def _box_model(tex: str, frm: list[float], to: list[float]) -> dict[str, Any]:
    return {
        "parent": "minecraft:block/block",
        "textures": {"all": tex, "particle": tex},
        "elements": [
            {
                "from": frm,
                "to": to,
                "faces": {d: {"texture": "#all"} for d in ("down", "up", "north", "south", "west", "east")},
            }
        ],
    }


def _cube_all(tex: str) -> dict[str, Any]:
    return {"parent": "minecraft:block/cube_all", "textures": {"all": tex}}


def _cube_bt(bottom: str, top: str, side: str) -> dict[str, Any]:
    return {"parent": "minecraft:block/cube_bottom_top", "textures": {"bottom": bottom, "top": top, "side": side}}


def _cube_col(end: str, side: str) -> dict[str, Any]:
    return {"parent": "minecraft:block/cube_column", "textures": {"end": end, "side": side}}


def _orientable(front: str, side: str, top: str, bottom: str | None = None) -> dict[str, Any]:
    if bottom is None or bottom == top:
        return {"parent": "minecraft:block/orientable", "textures": {"front": front, "side": side, "top": top}}
    return {"parent": "minecraft:block/orientable_with_bottom", "textures": {"front": front, "side": side, "top": top, "bottom": bottom}}


def _rot_for_facing(facing: str, vertical: bool = False) -> dict[str, Any]:
    if vertical:
        return {"x": 180} if facing == "down" else {}
    return {
        "north": {},
        "east": {"y": 90},
        "south": {"y": 180},
        "west": {"y": 270},
        "up": {"x": 270},
        "down": {"x": 90},
    }.get(facing, {})


def build_models_and_blockstates(ns_dir: Path) -> dict[str, int]:
    b = f"{NS}:block"
    m_dir = ns_dir / "models" / "block"
    mi_dir = ns_dir / "models" / "item"
    bs_dir = ns_dir / "blockstates"
    items_dir = ns_dir / "items"

    # Reused cube/box/orientable block model map: block_id -> (off_model_dict, optional_on_model_dict)
    def model_for_block(bid: str) -> tuple[dict[str, Any], dict[str, Any] | None]:
        # Active-capable machines & lamps
        if bid == "coke_oven":
            return _orientable(f"{b}/coke_oven_off", f"{b}/cokebrick", f"{b}/cokebrick"), _orientable(f"{b}/coke_oven_on", f"{b}/cokebrick", f"{b}/cokebrick")
        if bid == "blast_furnace":
            return _orientable(f"{b}/blast_furnace_off", f"{b}/blastbrick", f"{b}/blastbrick"), _orientable(f"{b}/blast_furnace_on", f"{b}/blastbrick", f"{b}/blastbrick")
        if bid == "alloy_smelter":
            return _orientable(f"{b}/alloy_smelter_off", f"{b}/alloybrick", f"{b}/alloybrick"), _orientable(f"{b}/alloy_smelter_on", f"{b}/alloybrick", f"{b}/alloybrick")
        if bid == "furnace_heater":
            return _orientable(f"{b}/furnace_heater_off", f"{b}/sheetmetal_steel", f"{b}/radiator"), _orientable(f"{b}/furnace_heater_on", f"{b}/sheetmetal_steel", f"{b}/radiator")
        if bid == "electric_lantern":
            return _box_model(f"{b}/lantern_off", [5, 0, 5], [11, 12, 11]), _box_model(f"{b}/lantern_on", [5, 0, 5], [11, 12, 11])
        if bid == "floodlight":
            return _box_model(f"{b}/lantern_off", [3, 0, 3], [13, 12, 13]), _box_model(f"{b}/lantern_on", [3, 0, 3], [13, 12, 13])

        # Capacitors
        if bid in ("capacitor_lv", "capacitor_mv", "capacitor_hv", "capacitor_creative"):
            return _cube_bt(f"{b}/capacitor_cap", f"{b}/capacitor_cap", f"{b}/{bid}"), None

        # Barrels, crates, benches
        if bid == "wooden_barrel":
            return _cube_col(f"{b}/barrel_wood_top", f"{b}/treated_wood_vertical"), None
        if bid == "metal_barrel":
            return _cube_col(f"{b}/barrel_metal_top", f"{b}/sheetmetal_iron"), None
        if bid == "crate":
            return _cube_all(f"{b}/treated_wood_packaged"), None
        if bid == "reinforced_crate":
            return _cube_all(f"{b}/basic_engineering"), None
        if bid == "workbench":
            return _box_model(f"{b}/treated_wood_horizontal", [0, 0, 0], [16, 15, 16]), None
        if bid == "craftingtable":
            return _cube_bt(f"{b}/treated_wood_horizontal", f"{b}/craftingtable", f"{b}/treated_wood_vertical"), None

        # Posts, fences, scaffolds, pipes, connectors, razor wire, lantern, conveyor
        if bid == "treated_post":
            return _box_model(f"{b}/treated_wood_vertical", [6, 0, 6], [10, 16, 10]), None
        if bid == "steel_post":
            return _box_model(f"{b}/sheetmetal_steel", [6, 0, 6], [10, 16, 10]), None
        if bid == "alu_post":
            return _box_model(f"{b}/sheetmetal_aluminum", [6, 0, 6], [10, 16, 10]), None
        if bid == "treated_fence":
            return _box_model(f"{b}/treated_wood_horizontal", [5, 0, 5], [11, 16, 11]), None
        if bid == "steel_fence":
            return _box_model(f"{b}/sheetmetal_steel", [6, 0, 6], [10, 16, 10]), None
        if bid == "steel_scaffolding_standard":
            return _cube_all(f"{b}/sheetmetal_steel"), None
        if bid == "alu_scaffolding_standard":
            return _cube_all(f"{b}/sheetmetal_aluminum"), None
        if bid == "fluid_pipe":
            return _box_model(f"{b}/sheetmetal_iron", [5, 5, 5], [11, 11, 11]), None
        if bid == "fluid_pump":
            return _cube_bt(f"{b}/sheetmetal_iron", f"{b}/machine_fluid", f"{b}/light_engineering"), None
        if bid == "lantern":
            return _box_model(f"{b}/lantern_on", [5, 0, 5], [11, 11, 11]), None
        if bid == "conveyor_basic":
            return {
                "parent": "minecraft:block/block",
                "textures": {"belt": f"{b}/conveyor_basic", "side": f"{b}/sheetmetal_steel", "particle": f"{b}/conveyor_basic"},
                "elements": [{
                    "from": [0, 0, 0], "to": [16, 1, 16],
                    "faces": {
                        "down": {"texture": "#side"}, "up": {"texture": "#belt"},
                        "north": {"texture": "#side"}, "south": {"texture": "#side"},
                        "west": {"texture": "#side"}, "east": {"texture": "#side"},
                    },
                }],
            }, None
        if bid == "razor_wire":
            return {"parent": "minecraft:block/cross", "textures": {"cross": f"{b}/razor_wire"}}, None
        if bid == "connector_lv" or bid == "connector_lv_relay":
            h = 9 if bid == "connector_lv" else 7
            return _box_model(f"{b}/sheetmetal_copper", [5, 0, 5], [11, h, 11]), None
        if bid == "connector_mv" or bid == "connector_mv_relay":
            h = 10 if bid == "connector_mv" else 8
            return _box_model(f"{b}/sheetmetal_electrum", [5, 0, 5], [11, h, 11]), None
        if bid == "connector_hv" or bid == "connector_hv_relay":
            h = 12 if bid == "connector_hv" else 9
            return _box_model(f"{b}/sheetmetal_steel", [4, 0, 4], [12, h, 12]), None
        if bid == "connector_redstone":
            return _box_model(f"{b}/rs_engineering", [5, 0, 5], [11, 9, 11]), None
        if bid == "connector_structural":
            return _box_model(f"{b}/light_engineering", [5, 0, 5], [11, 8, 11]), None
        if bid == "tesla_coil":
            return _box_model(f"{b}/coil_hv", [3, 0, 3], [13, 16, 13]), None
        if bid == "lightning_rod":
            return _box_model(f"{b}/sheetmetal_steel", [5, 0, 5], [11, 16, 11]), None
        if bid == "sample_drill":
            return _box_model(f"{b}/heavy_engineering", [2, 0, 2], [14, 16, 14]), None
        if bid == "blastfurnace_preheater":
            return _box_model(f"{b}/sheetmetal_iron", [2, 0, 2], [14, 16, 14]), None
        if bid == "charging_station":
            return _box_model(f"{b}/machine_light", [2, 0, 2], [14, 14, 14]), None
        if bid == "cloche":
            return _cube_bt(f"{b}/treated_wood_horizontal", f"{b}/insulating_glass", f"{b}/insulating_glass"), None

        # Machine & multiblock controllers (orientable sharing cohesive side/top frames)
        if bid == "advanced_blast_furnace":
            return _orientable(f"{b}/blast_furnace_on", f"{b}/blastbrick_reinforced", f"{b}/sheetmetal_steel"), None
        if bid in ("crusher", "excavator", "sawmill"):
            return _orientable(f"{b}/machine_crusher", f"{b}/heavy_engineering", f"{b}/sheetmetal_steel"), None
        if bid == "arc_furnace":
            return _orientable(f"{b}/machine_arc", f"{b}/blastbrick_reinforced", f"{b}/sheetmetal_steel"), None
        if bid in ("metal_press", "diesel_generator", "dynamo"):
            return _orientable(f"{b}/machine_heavy", f"{b}/heavy_engineering", f"{b}/radiator"), None
        if bid in ("refinery", "squeezer", "fermenter", "mixer", "bottling_machine"):
            return _orientable(f"{b}/machine_fluid", f"{b}/light_engineering", f"{b}/sheetmetal_iron"), None
        if bid in ("silo", "tank"):
            return _cube_all(f"{b}/sheetmetal_iron"), None

        # Direct 1:1 textures (ores, raw, storage, sheetmetal, bricks, concrete, wood, engineering, coils, cushion, glass)
        return _cube_all(f"{b}/{bid}"), None

    n_bmodels = 0
    n_bs = 0
    for bid, *_ in BLOCKS:
        off_m, on_m = model_for_block(bid)
        ca.write_json(m_dir / f"{bid}.json", off_m)
        n_bmodels += 1
        if on_m is not None:
            ca.write_json(m_dir / f"{bid}_on.json", on_m)
            n_bmodels += 1

        # Item model & MC 26.4.1 items/*.json
        if bid == "razor_wire":
            ca.write_json(mi_dir / f"{bid}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{b}/razor_wire"}})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}})
        else:
            ca.write_json(mi_dir / f"{bid}.json", {"parent": f"{NS}:block/{bid}"})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bid}"}})

        # Blockstate matching declared state_properties verbatim
        spec = STATE_SPECS.get(bid)
        if not spec:
            ca.write_json(bs_dir / f"{bid}.json", {"variants": {"": {"model": f"{NS}:block/{bid}"}}})
        else:
            sp = spec["state_properties"]
            keys = sorted(sp.keys())
            val_lists = [["false", "true"] if sp[k]["type"] == "boolean" else sp[k]["values"] for k in keys]
            variants: dict[str, Any] = {}
            is_vert = (bid == "electric_lantern")
            for combo in itertools.product(*val_lists):
                kv = dict(zip(keys, combo))
                vkey = ",".join(f"{k}={kv[k]}" for k in keys)
                model_ref = f"{NS}:block/{bid}_on" if (kv.get("active") == "true" and on_m is not None) else f"{NS}:block/{bid}"
                entry: dict[str, Any] = {"model": model_ref}
                if "facing" in kv:
                    entry.update(_rot_for_facing(kv["facing"], vertical=is_vert))
                variants[vkey] = entry
            ca.write_json(bs_dir / f"{bid}.json", {"variants": variants})
        n_bs += 1

    return {"block_models": n_bmodels, "blockstates": n_bs}


def _ie_item_color(iid: str) -> tuple[int, int, int] | None:
    low = iid.lower()
    for key in ("uranium", "constantan", "electrum", "aluminum", "silver", "nickel", "copper", "steel", "lead", "gold", "iron"):
        if key in low:
            return IE_COLORS[key]
    if "creosote" in low or "treated" in low or "duroplast" in low or "wood" in low:
        return IE_COLORS["treated"]
    if "redstone" in low:
        return IE_COLORS["redstone"]
    if "graphite" in low or "coke" in low or "slag" in low:
        return (56, 58, 66)
    if "biodiesel" in low or "plantoil" in low:
        return (206, 178, 64)
    if "ethanol" in low or "herbicide" in low:
        return (116, 198, 132)
    if "concrete" in low:
        return IE_COLORS["concrete"]
    if "brass" in low:
        return IE_COLORS["brass"]
    return None


def _ie_item_cat(iid: str) -> str:
    low = iid.lower()
    if "wirecoil" in low:
        return "gear"
    if "wire_" in low:
        return "rod"
    if "stick_" in low or "electrode" in low:
        return "rod"
    if "mold_" in low or "circuit" in low or "blueprint" in low:
        return "plate"
    if "bullet_" in low or "empty_casing" in low or "empty_shell" in low:
        return "nugget"
    if "drillhead" in low or "rockcutter" in low:
        return "pickaxe"
    if "sawblade" in low or "grindingdisk" in low:
        return "gear"
    if "revolver" in low or "railgun" in low or "chemthrower" in low:
        return "sword"
    if "earmuffs" in low:
        return "helmet"
    if "faraday_suit_head" in low:
        return "helmet"
    if "faraday_suit_chest" in low:
        return "chest"
    if "faraday_suit_legs" in low:
        return "leggings"
    if "faraday_suit_feet" in low:
        return "boots"
    if "bucket" in low or "jerrycan" in low or "electron_tube" in low or "light_bulb" in low:
        return "bottle"
    if "component_" in low:
        return "plate"
    return ca.infer_category(iid, is_block=False)


def build_item_assets(ns_dir: Path) -> int:
    tex_dir = ns_dir / "textures" / "item"
    mi_dir = ns_dir / "models" / "item"
    items_dir = ns_dir / "items"
    for iid, _tpl, _stk in ITEMS:
        cat = _ie_item_cat(iid)
        col = _ie_item_color(iid)
        img = ca.make_texture(NS, iid, is_block=False, category=cat, color=col)
        ca.save_png(img, tex_dir / f"{iid}.png")
        handheld = cat in ("sword", "pickaxe", "axe", "shovel", "hoe", "rod")
        ca.write_json(mi_dir / f"{iid}.json", {
            "parent": "minecraft:item/handheld" if handheld else "minecraft:item/generated",
            "textures": {"layer0": f"{NS}:item/{iid}"},
        })
        ca.write_json(items_dir / f"{iid}.json", {
            "model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"},
        })
    return len(ITEMS)


def block_loot_table(bid: str) -> dict[str, Any]:
    raw_drop = ORE_RAW_DROPS.get(bid)
    if raw_drop:
        return {
            "type": "minecraft:block",
            "pools": [{
                "entries": [{
                    "type": "minecraft:alternatives",
                    "children": [
                        {"type": "minecraft:item", "condition": "minecraft:tool/can_silk_touch", "name": f"{NS}:{bid}"},
                        {
                            "type": "minecraft:item",
                            "modifier": [
                                {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune", "formula": "minecraft:ore_drops"},
                                {"type": "minecraft:explosion_decay"},
                            ],
                            "name": raw_drop,
                        },
                    ],
                }],
                "rolls": 1,
            }],
            "random_sequence": f"{NS}:blocks/{bid}",
        }
    return {
        "type": "minecraft:block",
        "pools": [{
            "condition": {"type": "minecraft:survives_explosion"},
            "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
            "rolls": 1,
        }],
        "random_sequence": f"{NS}:blocks/{bid}",
    }


def _humanize(s: str) -> str:
    acr = {"lv": "LV", "mv": "MV", "hv": "HV", "rs": "Redstone", "alu": "Aluminum", "he": "HE", "hop": "HOP"}
    return " ".join(acr.get(w, w.capitalize()) for w in s.split("_"))


def main() -> None:
    ns_dir = ASSETS_DIR / NS
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    (ns_dir / "textures" / "block").mkdir(parents=True, exist_ok=True)
    (ns_dir / "textures" / "item").mkdir(parents=True, exist_ok=True)
    (ns_dir / "models" / "block").mkdir(parents=True, exist_ok=True)
    (ns_dir / "models" / "item").mkdir(parents=True, exist_ok=True)
    (ns_dir / "blockstates").mkdir(parents=True, exist_ok=True)
    (ns_dir / "items").mkdir(parents=True, exist_ok=True)
    (ns_dir / "lang").mkdir(parents=True, exist_ok=True)

    # Regenerate Horizon data declarations & loot tables (preserve state_properties verbatim)
    if HORIZON_DATA.exists():
        shutil.rmtree(HORIZON_DATA)
    damage_type_dir = MOD_DIR / "data" / NS / "damage_type"
    if damage_type_dir.exists():
        shutil.rmtree(damage_type_dir)
    loot_dir = MOD_DIR / "data" / NS / "loot_table" / "blocks"
    if loot_dir.exists():
        shutil.rmtree(loot_dir)

    tab_items: list[str] = []
    for bid, template, hardness, resistance, sound_block, req_tool, occludes in BLOCKS:
        bdecl: dict[str, Any] = {
            "template": template,
            "item": True,
            "properties": {
                "hardness": hardness,
                "explosion_resistance": resistance,
                "sounds": sound_block,
                "requires_tool": req_tool,
                "occludes": occludes,
            },
        }
        if bid in STATE_SPECS:
            bdecl.update(STATE_SPECS[bid])
        ca.write_json(HORIZON_DATA / "block" / f"{bid}.json", bdecl)
        ca.write_json(loot_dir / f"{bid}.json", block_loot_table(bid))
        tab_items.append(f"{NS}:{bid}")

    for iid, template, stack_size in ITEMS:
        payload: dict[str, Any] = {"template": template}
        if stack_size != 64:
            payload["max_stack_size"] = stack_size
        ca.write_json(HORIZON_DATA / "item" / f"{iid}.json", payload)
        tab_items.append(f"{NS}:{iid}")

    for dt_id, msg_id in DAMAGE_TYPES:
        ca.write_json(damage_type_dir / f"{dt_id}.json", {
            "exhaustion": 0.1,
            "message_id": msg_id,
            "scaling": "when_caused_by_living_non_player",
        })

    ca.write_json(HORIZON_DATA / "creative_tab" / "main.json", {
        "title": "itemGroup.immersiveengineering",
        "icon": f"{NS}:hammer",
        "items": tab_items,
    })

    # Clean-room pixel art & assets
    tex_stats = generate_block_textures(ns_dir / "textures" / "block")
    mb_stats = build_models_and_blockstates(ns_dir)
    n_items = build_item_assets(ns_dir)

    lang: dict[str, str] = {
        f"itemGroup.{NS}": "Immersive Engineering",
        f"itemGroup.{NS}.main": "Immersive Engineering",
    }
    for bid, *_ in BLOCKS:
        lang[f"block.{NS}.{bid}"] = _humanize(bid)
    for iid, *_ in ITEMS:
        lang[f"item.{NS}.{iid}"] = _humanize(iid)
    ca.write_json(ns_dir / "lang" / "en_us.json", dict(sorted(lang.items())))

    print(
        f"[CLEAN_ROOM_ORIGINAL] immersiveengineering: {len(BLOCKS)} blocks ({len(STATE_SPECS)} stateful), "
        f"{n_items} standalone items ({len(BLOCKS)+n_items} total), {len(DAMAGE_TYPES)} damage types, "
        f"{tex_stats['block_pngs']} unique block PNGs, {mb_stats['block_models']} block models, "
        f"{mb_stats['blockstates']} blockstates, {len(lang)} lang keys (0 [[jar]] refs)."
    )


if __name__ == "__main__":
    main()
