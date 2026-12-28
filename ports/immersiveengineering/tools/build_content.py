#!/usr/bin/env python3
"""Clean-room Horizon 26.4.1 content declaration builder for Immersive Engineering.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/assets/.
- Emits clean-room Horizon block, item, and creative tab JSON declarations under
  mod/data/immersiveengineering/horizon/ so Horizon registers real IE blocks & items.
- Ensures every block `"sounds"` value is a real Minecraft block ID (never a sound-group name).
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
HORIZON_DATA = MOD_DIR / "data" / "immersiveengineering" / "horizon"
ASSETS_DIR = MOD_DIR / "assets"

NS = "immersiveengineering"

# Clean-room block declarations grouped by material archetype.
# Tuple: (id, template, hardness, resistance, sound_block_id, requires_tool, occludes)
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
    ("connector_lv", "minecraft:iron_bars", 2.0, 6.0, "minecraft:copper_block", True, False),
    ("connector_lv_relay", "minecraft:iron_bars", 2.0, 6.0, "minecraft:copper_block", True, False),
    ("connector_mv", "minecraft:iron_bars", 2.0, 6.0, "minecraft:gold_block", True, False),
    ("connector_mv_relay", "minecraft:iron_bars", 2.0, 6.0, "minecraft:gold_block", True, False),
    ("connector_hv", "minecraft:iron_bars", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("connector_hv_relay", "minecraft:iron_bars", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("connector_redstone", "minecraft:iron_bars", 2.0, 6.0, "minecraft:stone", True, False),
    ("connector_structural", "minecraft:iron_bars", 2.0, 6.0, "minecraft:iron_block", True, False),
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
    ("craftingtable", "minecraft:crafting_table", 2.5, 5.0, "minecraft:oak_planks", False, True),
    ("lantern", "minecraft:lantern", 1.0, 3.0, "minecraft:iron_block", False, False),
    ("electric_lantern", "minecraft:lantern", 1.0, 3.0, "minecraft:iron_block", False, False),
    ("floodlight", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", False, False),
    ("razor_wire", "minecraft:cobweb", 2.0, 4.0, "minecraft:iron_block", True, False),
    ("tesla_coil", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("lightning_rod", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("cushion", "minecraft:white_wool", 0.8, 0.8, "minecraft:white_wool", False, False),
]

# Clean-room item declarations: (id, template, max_stack_size)
ITEMS: list[tuple[str, str, int]] = [
    # Tools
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
    # Wire coils
    ("wirecoil_copper", "minecraft:copper_ingot", 64),
    ("wirecoil_copper_ins", "minecraft:copper_ingot", 64),
    ("wirecoil_electrum", "minecraft:gold_ingot", 64),
    ("wirecoil_electrum_ins", "minecraft:gold_ingot", 64),
    ("wirecoil_steel", "minecraft:iron_ingot", 64),
    ("wirecoil_structure_rope", "minecraft:string", 64),
    ("wirecoil_structure_steel", "minecraft:iron_ingot", 64),
    ("wirecoil_redstone", "minecraft:redstone", 64),
    # Ingots
    ("ingot_aluminum", "minecraft:iron_ingot", 64),
    ("ingot_lead", "minecraft:iron_ingot", 64),
    ("ingot_silver", "minecraft:iron_ingot", 64),
    ("ingot_nickel", "minecraft:iron_ingot", 64),
    ("ingot_uranium", "minecraft:iron_ingot", 64),
    ("ingot_constantan", "minecraft:copper_ingot", 64),
    ("ingot_electrum", "minecraft:gold_ingot", 64),
    ("ingot_steel", "minecraft:iron_ingot", 64),
    ("ingot_hop_graphite", "minecraft:iron_ingot", 64),
    # Raw metals
    ("raw_aluminum", "minecraft:raw_iron", 64),
    ("raw_lead", "minecraft:raw_iron", 64),
    ("raw_silver", "minecraft:raw_iron", 64),
    ("raw_nickel", "minecraft:raw_iron", 64),
    ("raw_uranium", "minecraft:raw_iron", 64),
    # Nuggets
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
    # Plates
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
    # Dusts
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
    # Wires & rods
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
    # Resources & components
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
    # Press molds
    ("mold_plate", "minecraft:iron_ingot", 1),
    ("mold_gear", "minecraft:iron_ingot", 1),
    ("mold_rod", "minecraft:iron_ingot", 1),
    ("mold_bullet_casing", "minecraft:iron_ingot", 1),
    ("mold_wire", "minecraft:iron_ingot", 1),
    ("mold_packing_4", "minecraft:iron_ingot", 1),
    ("mold_packing_9", "minecraft:iron_ingot", 1),
    ("mold_unpacking", "minecraft:iron_ingot", 1),
    # Gun parts & ammo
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
    # Fluid buckets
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
    # Armor (exact IE 12.4.2-194 IDs matching jar models)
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
    # Steel tools
    ("pickaxe_steel", "minecraft:iron_pickaxe", 1),
    ("shovel_steel", "minecraft:iron_shovel", 1),
    ("axe_steel", "minecraft:iron_axe", 1),
    ("hoe_steel", "minecraft:iron_hoe", 1),
    ("sword_steel", "minecraft:iron_sword", 1),
]


# Clean-room damage type declarations: (id, message_id)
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

FORBIDDEN_SOUND_GROUPS = {
    "minecraft:iron_block",
    "minecraft:oak_planks",
    "minecraft:white_wool",
    "minecraft:grass_block",
}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main() -> None:
    # Enforce ARR_USE_JAR: keep mod/assets/ strictly empty (no copied upstream assets).
    if ASSETS_DIR.exists():
        for child in list(ASSETS_DIR.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    # Clean & regenerate clean-room Horizon declarations.
    if HORIZON_DATA.exists():
        shutil.rmtree(HORIZON_DATA)
    damage_type_dir = MOD_DIR / "data" / NS / "damage_type"
    if damage_type_dir.exists():
        shutil.rmtree(damage_type_dir)

    tab_items: list[str] = []

    for bid, template, hardness, resistance, sound_block, req_tool, occludes in BLOCKS:
        assert sound_block not in FORBIDDEN_SOUND_GROUPS, f"Invalid sound group {sound_block} for {bid}"
        write_json(
            HORIZON_DATA / "block" / f"{bid}.json",
            {
                "template": template,
                "item": True,
                "properties": {
                    "hardness": hardness,
                    "explosion_resistance": resistance,
                    "sounds": sound_block,
                    "requires_tool": req_tool,
                    "occludes": occludes,
                },
            },
        )
        tab_items.append(f"{NS}:{bid}")

    for iid, template, stack_size in ITEMS:
        payload: dict[str, object] = {"template": template}
        if stack_size != 64:
            payload["max_stack_size"] = stack_size
        write_json(HORIZON_DATA / "item" / f"{iid}.json", payload)
        tab_items.append(f"{NS}:{iid}")

    for dt_id, msg_id in DAMAGE_TYPES:
        write_json(
            damage_type_dir / f"{dt_id}.json",
            {
                "exhaustion": 0.1,
                "message_id": msg_id,
                "scaling": "when_caused_by_living_non_player",
            },
        )

    write_json(
        HORIZON_DATA / "creative_tab" / "main.json",
        {
            "title": "itemGroup.immersiveengineering",
            "icon": f"{NS}:hammer",
            "items": tab_items,
        },
    )

    print(
        f"[ARR_USE_JAR] Generated clean-room Horizon declarations: "
        f"{len(BLOCKS)} blocks, {len(ITEMS)} items, {len(DAMAGE_TYPES)} damage types, 1 creative tab. "
        f"mod/assets/ kept empty (assets wired via [[jar]] in horizon-mod.toml)."
    )


if __name__ == "__main__":
    main()
