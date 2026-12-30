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
    # Connectors & relays (use minecraft:iron_block + occludes=false to avoid iron_bars native property collision)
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
    "minecraft:metal",
    "minecraft:wood",
    "minecraft:wool",
    "minecraft:grass",
}

# Ore blocks that drop their raw metal (with silk touch & fortune).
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

JAR_CANDIDATES = [
    Path.home() / ".local/share/horizon/jars/862523e84747a8b7eaa65f9b3c337fa832ef9efd0545c27f68e350e01f482c7a1242d0e4bdc2caff3d7eb033508b43a353fcd7150c9b544d0c05765ca2a551b3.jar",
    Path("/home/dawn/Desktop/atm10A server files/mods/ImmersiveEngineering-1.21.1-12.4.2-194.jar"),
]


def _box_model(tex: str, frm: list[float], to: list[float], parent: str = "minecraft:block/block") -> dict[str, object]:
    """Build a clean-room single-box JSON model referencing a single texture."""
    return {
        "parent": parent,
        "textures": {"all": tex, "particle": tex},
        "elements": [
            {
                "from": frm,
                "to": to,
                "faces": {
                    "down": {"texture": "#all"},
                    "up": {"texture": "#all"},
                    "north": {"texture": "#all"},
                    "south": {"texture": "#all"},
                    "west": {"texture": "#all"},
                    "east": {"texture": "#all"},
                },
            }
        ],
    }


def _cube_all(tex: str) -> dict[str, object]:
    return {"parent": "minecraft:block/cube_all", "textures": {"all": tex}}


def _cube_bt(bottom: str, top: str, side: str) -> dict[str, object]:
    return {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {"bottom": bottom, "top": top, "side": side},
    }


def _cube_col(end: str, side: str) -> dict[str, object]:
    return {
        "parent": "minecraft:block/cube_column",
        "textures": {"end": end, "side": side},
    }


def _orientable(front: str, side: str, top: str, bottom: str | None = None) -> dict[str, object]:
    if bottom is None or bottom == top:
        return {
            "parent": "minecraft:block/orientable",
            "textures": {"front": front, "side": side, "top": top},
        }
    return {
        "parent": "minecraft:block/orientable_with_bottom",
        "textures": {"front": front, "side": side, "top": top, "bottom": bottom},
    }


def _item_parent(parent_model: str) -> dict[str, object]:
    return {"parent": parent_model}


def _item_2d(tex: str, handheld: bool = False) -> dict[str, object]:
    return {
        "parent": "minecraft:item/handheld" if handheld else "minecraft:item/generated",
        "textures": {"layer0": tex},
    }


def build_cleanroom_models() -> dict[str, dict[str, object]]:
    """Return clean-room MC 26.4.1 JSON model overrides replacing ALL NeoForge/IE custom loaders.

    Every texture points to an existing PNG inside the user's [[jar]] layer (or vanilla minecraft:*);
    zero PNG/OGG/upstream asset files are ever copied into mod/assets/.
    """
    b = f"{NS}:block"
    i = f"{NS}:item"
    models: dict[str, dict[str, object]] = {
        # Furnaces & basic multiblock split models (exact inner textures)
        "block/alloy_smelter_off_split": _orientable(
            f"{b}/multiblocks/alloy_smelter_off",
            f"{b}/multiblocks/alloy_smelter_side",
            f"{b}/multiblocks/alloy_smelter_top",
            f"{b}/multiblocks/alloy_smelter_bottom",
        ),
        "block/alloy_smelter_on_split": _orientable(
            f"{b}/multiblocks/alloy_smelter_on",
            f"{b}/multiblocks/alloy_smelter_side",
            f"{b}/multiblocks/alloy_smelter_top",
            f"{b}/multiblocks/alloy_smelter_bottom",
        ),
        "block/blast_furnace_off_split": _cube_all(f"{b}/multiblocks/blast_furnace_off"),
        "block/blast_furnace_on_split": _cube_all(f"{b}/multiblocks/blast_furnace_on"),
        "block/coke_oven_off_split": _cube_all(f"{b}/multiblocks/coke_oven_off"),
        "block/coke_oven_on_split": _cube_all(f"{b}/multiblocks/coke_oven_on"),
        "block/blastfurnace_advanced_split": _cube_all(f"{b}/multiblocks/blast_furnace_advanced"),
        # Multiblock split models
        "block/metal_multiblock/arc_furnace_split": _cube_all(f"{b}/multiblocks/arc_furnace"),
        "block/metal_multiblock/arc_furnace_mirrored_split": _cube_all(f"{b}/multiblocks/arc_furnace"),
        "block/metal_multiblock/bottling_machine_split": _cube_bt(
            f"{b}/metal/sheetmetal_iron",
            f"{b}/metal/sheetmetal_iron",
            f"{b}/metal_decoration/light_engineering",
        ),
        "block/metal_multiblock/bottling_machine_mirrored_split": _cube_bt(
            f"{b}/metal/sheetmetal_iron",
            f"{b}/metal/sheetmetal_iron",
            f"{b}/metal_decoration/light_engineering",
        ),
        "block/metal_multiblock/crusher_split": _cube_bt(
            f"{b}/metal/sheetmetal_steel",
            f"{b}/metal/sheetmetal_steel",
            f"{b}/metal_decoration/heavy_engineering",
        ),
        "block/metal_multiblock/crusher_mirrored_split": _cube_bt(
            f"{b}/metal/sheetmetal_steel",
            f"{b}/metal/sheetmetal_steel",
            f"{b}/metal_decoration/heavy_engineering",
        ),
        "block/metal_multiblock/diesel_generator_split": _cube_all(f"{b}/multiblocks/diesel_generator"),
        "block/metal_multiblock/diesel_generator_mirrored_split": _cube_all(f"{b}/multiblocks/diesel_generator"),
        "block/metal_multiblock/excavator_split": _cube_all(f"{b}/multiblocks/excavator"),
        "block/metal_multiblock/excavator_mirrored_split": _cube_all(f"{b}/multiblocks/excavator"),
        "block/metal_multiblock/fermenter_split": _cube_bt(
            f"{b}/metal/sheetmetal_iron",
            f"{b}/metal/sheetmetal_iron",
            f"{b}/metal_decoration/light_engineering",
        ),
        "block/metal_multiblock/fermenter_mirrored_split": _cube_bt(
            f"{b}/metal/sheetmetal_iron",
            f"{b}/metal/sheetmetal_iron",
            f"{b}/metal_decoration/light_engineering",
        ),
        "block/metal_multiblock/lightningrod_split": _box_model(f"{b}/multiblocks/lightningrod", [4, 0, 4], [12, 16, 12]),
        "block/metal_multiblock/metal_press_split": _cube_all(f"{b}/multiblocks/metal_press"),
        "block/metal_multiblock/metal_press_mirrored_split": _cube_all(f"{b}/multiblocks/metal_press"),
        "block/metal_multiblock/mixer_split": _cube_all(f"{b}/multiblocks/mixer"),
        "block/metal_multiblock/mixer_mirrored_split": _cube_all(f"{b}/multiblocks/mixer"),
        "block/metal_multiblock/refinery_split": _cube_all(f"{b}/multiblocks/refinery"),
        "block/metal_multiblock/refinery_mirrored_split": _cube_all(f"{b}/multiblocks/refinery"),
        "block/metal_multiblock/sawmill_split": _cube_all(f"{b}/multiblocks/sawmill"),
        "block/metal_multiblock/sawmill_mirrored_split": _cube_all(f"{b}/multiblocks/sawmill"),
        "block/metal_multiblock/silo_split": _cube_all(f"{b}/metal/sheetmetal_iron"),
        "block/metal_multiblock/squeezer_split": _cube_all(f"{b}/multiblocks/squeezer"),
        "block/metal_multiblock/squeezer_mirrored_split": _cube_all(f"{b}/multiblocks/squeezer"),
        "block/metal_multiblock/tank_split": _cube_all(f"{b}/metal/sheetmetal_iron"),
        # Capacitors & barrels & pump bottom (conf_sides)
        "block/metal_device/capacitor_lv": _cube_bt(
            f"{b}/metal_device/capacitor_lv_down_none",
            f"{b}/metal_device/capacitor_lv_up_none",
            f"{b}/metal_device/capacitor_lv_side_none",
        ),
        "block/metal_device/capacitor_mv": _cube_bt(
            f"{b}/metal_device/capacitor_mv_down_none",
            f"{b}/metal_device/capacitor_mv_up_none",
            f"{b}/metal_device/capacitor_mv_side_none",
        ),
        "block/metal_device/capacitor_hv": _cube_bt(
            f"{b}/metal_device/capacitor_hv_down_none",
            f"{b}/metal_device/capacitor_hv_up_none",
            f"{b}/metal_device/capacitor_hv_side_none",
        ),
        "block/metal_device/capacitor_creative": _cube_bt(
            f"{b}/metal_device/capacitor_creative_down_none",
            f"{b}/metal_device/capacitor_creative_up_none",
            f"{b}/metal_device/capacitor_creative_side_none",
        ),
        "metal_devices/barrel": _cube_col(
            f"{b}/metal_device/barrel_up_none",
            f"{b}/metal_device/barrel_side",
        ),
        "wooden_devices/barrel": _cube_col(
            f"{b}/wooden_device/barrel_up_none",
            f"{b}/wooden_device/barrel_side",
        ),
        "metal_device/pump_bottom": _cube_bt(
            f"{b}/metal_device/fluid_pump_up_none",
            f"{b}/metal_device/fluid_pump_top",
            f"{b}/metal_device/fluid_pump_side_none",
        ),
        # Metal devices (100%-opaque real IE textures where OBJ atlas sheets are sparse)
        "block/metal_device/blastfurnace_preheater_split": _box_model(f"{b}/metal/sheetmetal_iron", [2, 0, 2], [14, 16, 14]),
        "metal_device/charging_station": _box_model(f"{b}/metal_device/charging_station", [2, 0, 2], [14, 14, 14]),
        "block/metal_device/cloche_split": _box_model(f"{b}/wooden_decoration/treated_wood_horizontal", [2, 0, 2], [14, 16, 14]),
        "block/metal_device/core_drill_split": _box_model(f"{b}/metal_decoration/heavy_engineering", [2, 0, 2], [14, 16, 14]),
        "block/metal_device/e_lantern_off": _box_model(f"{b}/metal_decoration/cagelamp", [5, 0, 5], [11, 12, 11]),
        "block/metal_device/e_lantern_on": _box_model(f"{b}/metal_decoration/cagelamp_on", [5, 0, 5], [11, 12, 11]),
        "block/metal_device/floodlight_off": _box_model(f"{b}/metal_device/floodlight", [3, 0, 3], [13, 12, 13]),
        "block/metal_device/floodlight_on": _box_model(f"{b}/metal_device/floodlight_on", [3, 0, 3], [13, 12, 13]),
        "block/metal_device/fluid_pipe": _box_model(f"{b}/metal_device/fluid_pipe", [5, 5, 5], [11, 11, 11]),
        "block/metal_device/fluid_pump": _box_model(f"{b}/metal_device/fluid_pump_side_none", [2, 0, 2], [14, 16, 14]),
        "block/metal_device/teslacoil_split": _box_model(f"{b}/metal_device/teslacoil", [3, 0, 3], [13, 16, 13]),
        # Connectors & relays (100%-opaque real IE metal/engineering textures on insulator boxes)
        "block/connector/connector_lv": _box_model(f"{b}/metal/sheetmetal_copper", [5, 0, 5], [11, 9, 11]),
        "block/connector/relay_lv": _box_model(f"{b}/metal/sheetmetal_copper", [5, 0, 5], [11, 7, 11]),
        "block/connector/connector_mv": _box_model(f"{b}/metal/sheetmetal_electrum", [5, 0, 5], [11, 10, 11]),
        "block/connector/relay_mv": _box_model(f"{b}/metal/sheetmetal_electrum", [5, 0, 5], [11, 8, 11]),
        "block/connector/connector_hv": _box_model(f"{b}/metal/sheetmetal_steel", [4, 0, 4], [12, 12, 12]),
        "block/connector/relay_hv": _box_model(f"{b}/metal/sheetmetal_steel", [4, 0, 4], [12, 9, 12]),
        "block/connector/connector_redstone": _box_model(f"{b}/metal_decoration/redstone_engineering", [5, 0, 5], [11, 9, 11]),
        "block/connector/connector_structural": _box_model(f"{b}/metal_decoration/light_engineering", [5, 0, 5], [11, 8, 11]),
        # Posts, lantern, razor wire, conveyor, wooden devices
        "block/alu_post_split": _box_model(f"{b}/metal_decoration/aluminum_post", [6, 0, 6], [10, 16, 10]),
        "block/steel_post_split": _box_model(f"{b}/metal_decoration/steel_post", [6, 0, 6], [10, 16, 10]),
        "block/treated_post_split": _box_model(f"{b}/wooden_decoration/post", [6, 0, 6], [10, 16, 10]),
        "block/lantern": _box_model(f"{b}/metal_decoration/lantern", [5, 0, 5], [11, 11, 11]),
        "block/razor_wire": {
            "parent": "minecraft:block/cross",
            "textures": {"cross": f"{b}/metal_decoration/razor_wire"},
        },
        "block/conveyor_basic": {
            "parent": "minecraft:block/block",
            "textures": {
                "belt": f"{b}/conveyor/conveyor",
                "side": f"{b}/conveyor/casing_side",
                "particle": f"{b}/conveyor/conveyor",
            },
            "elements": [
                {
                    "from": [0, 0, 0],
                    "to": [16, 1, 16],
                    "faces": {
                        "down": {"texture": "#side"},
                        "up": {"texture": "#belt"},
                        "north": {"texture": "#side"},
                        "south": {"texture": "#side"},
                        "west": {"texture": "#side"},
                        "east": {"texture": "#side"},
                    },
                }
            ],
        },
        "block/wooden_device/craftingtable": _box_model(f"{b}/wooden_device/craftingtable", [0, 0, 0], [16, 16, 16]),
        "block/wooden_device/workbench_split": _box_model(f"{b}/wooden_decoration/treated_wood_horizontal", [0, 0, 0], [16, 15, 16]),
        # Block-item OBJ overrides -> inherit clean-room block models
        "item/advanced_blast_furnace": _item_parent(f"{b}/blastfurnace_advanced_split"),
        "item/alu_post": _item_parent(f"{b}/alu_post_split"),
        "item/arc_furnace": _item_parent(f"{b}/metal_multiblock/arc_furnace_split"),
        "item/blastfurnace_preheater": _item_parent(f"{b}/metal_device/blastfurnace_preheater_split"),
        "item/bottling_machine": _item_parent(f"{b}/metal_multiblock/bottling_machine_split"),
        "item/cloche": _item_parent(f"{b}/metal_device/cloche_split"),
        "item/connector_hv": _item_parent(f"{b}/connector/connector_hv"),
        "item/connector_hv_relay": _item_parent(f"{b}/connector/relay_hv"),
        "item/connector_lv": _item_parent(f"{b}/connector/connector_lv"),
        "item/connector_lv_relay": _item_parent(f"{b}/connector/relay_lv"),
        "item/connector_mv": _item_parent(f"{b}/connector/connector_mv"),
        "item/connector_mv_relay": _item_parent(f"{b}/connector/relay_mv"),
        "item/connector_redstone": _item_parent(f"{b}/connector/connector_redstone"),
        "item/connector_structural": _item_parent(f"{b}/connector/connector_structural"),
        "item/conveyor_basic": _item_parent(f"{b}/conveyor_basic"),
        "item/craftingtable": _item_parent(f"{b}/wooden_device/craftingtable"),
        "item/crusher": _item_parent(f"{b}/metal_multiblock/crusher_split"),
        "item/diesel_generator": _item_parent(f"{b}/metal_multiblock/diesel_generator_split"),
        "item/electric_lantern": _item_parent(f"{b}/metal_device/e_lantern_on"),
        "item/excavator": _item_parent(f"{b}/metal_multiblock/excavator_split"),
        "item/fermenter": _item_parent(f"{b}/metal_multiblock/fermenter_split"),
        "item/floodlight": _item_parent(f"{b}/metal_device/floodlight_on"),
        "item/fluid_pipe": _item_parent(f"{b}/metal_device/fluid_pipe"),
        "item/fluid_pump": _item_parent(f"{b}/metal_device/fluid_pump"),
        "item/lantern": _item_parent(f"{b}/lantern"),
        "item/lightning_rod": _item_parent(f"{b}/metal_multiblock/lightningrod_split"),
        "item/metal_press": _item_parent(f"{b}/metal_multiblock/metal_press_split"),
        "item/mixer": _item_parent(f"{b}/metal_multiblock/mixer_split"),
        "item/razor_wire": _item_parent(f"{b}/razor_wire"),
        "item/refinery": _item_parent(f"{b}/metal_multiblock/refinery_split"),
        "item/sample_drill": _item_parent(f"{b}/metal_device/core_drill_split"),
        "item/sawmill": _item_parent(f"{b}/metal_multiblock/sawmill_split"),
        "item/silo": _item_parent(f"{b}/metal_multiblock/silo_split"),
        "item/squeezer": _item_parent(f"{b}/metal_multiblock/squeezer_split"),
        "item/steel_post": _item_parent(f"{b}/steel_post_split"),
        "item/tank": _item_parent(f"{b}/metal_multiblock/tank_split"),
        "item/tesla_coil": _item_parent(f"{b}/metal_device/teslacoil_split"),
        "item/treated_post": _item_parent(f"{b}/treated_post_split"),
        "item/workbench": _item_parent(f"{b}/wooden_device/workbench_split"),
        # Tool & weapon OBJ item overrides -> clean-room 2D item models using jar textures
        "item/buzzsaw": _item_2d(f"{i}/buzzsaw_diesel", handheld=True),
        "item/chemthrower": _item_2d(f"{i}/chemthrower", handheld=True),
        "item/drill": _item_2d(f"{i}/drill_diesel", handheld=True),
        "item/railgun": _item_2d(f"{i}/railgun", handheld=True),
        "item/revolver": _item_2d(f"{i}/revolvers/revolver", handheld=True),
        "item/shield": _box_model(f"{b}/wooden_decoration/treated_wood", [2, 0, 7], [14, 16, 9], parent="minecraft:block/block"),
        "item/toolbox": _item_2d(f"{i}/toolbox"),
        "item/voltmeter": _item_2d(f"{i}/tool_voltmeter"),
        # Legacy faraday_suit_* items -> map to real IE 12.4.2-194 armor_faraday_* textures
        "item/faraday_suit_head": _item_2d(f"{i}/armor_faraday_helmet"),
        "item/faraday_suit_chest": _item_2d(f"{i}/armor_faraday_chestplate"),
        "item/faraday_suit_legs": _item_2d(f"{i}/armor_faraday_leggings"),
        "item/faraday_suit_feet": _item_2d(f"{i}/armor_faraday_boots"),
    }
    return models


def verify_model_textures_in_jar(models: dict[str, dict[str, object]]) -> None:
    """Assert every non-minecraft texture ref in clean-room model overrides exists in the jar."""
    import zipfile

    jar = next((p for p in JAR_CANDIDATES if p.is_file()), None)
    if jar is None:
        return
    with zipfile.ZipFile(jar, "r") as zf:
        tex_set = {
            n[len(f"assets/{NS}/textures/"):-4]
            for n in zf.namelist()
            if n.startswith(f"assets/{NS}/textures/") and n.endswith(".png")
        }
    missing: list[tuple[str, str, str]] = []
    for mpath, mdata in models.items():
        texs = mdata.get("textures")
        if isinstance(texs, dict):
            for tk, tv in texs.items():
                if isinstance(tv, str) and tv.startswith(f"{NS}:"):
                    rel = tv.split(":", 1)[1]
                    if rel not in tex_set:
                        missing.append((mpath, tk, tv))
    if missing:
        raise SystemExit(f"Missing jar textures in clean-room models: {missing}")


def block_loot_table(bid: str) -> dict[str, object]:
    """Emit a clean-room MC 26.4.1 block loot table (singular condition, int rolls, modifier)."""
    raw_drop = ORE_RAW_DROPS.get(bid)
    if raw_drop:
        return {
            "type": "minecraft:block",
            "pools": [
                {
                    "entries": [
                        {
                            "type": "minecraft:alternatives",
                            "children": [
                                {
                                    "type": "minecraft:item",
                                    "condition": "minecraft:tool/can_silk_touch",
                                    "name": f"{NS}:{bid}",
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
                                    "name": raw_drop,
                                },
                            ],
                        }
                    ],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"{NS}:blocks/{bid}",
        }
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                "rolls": 1,
            }
        ],
        "random_sequence": f"{NS}:blocks/{bid}",
    }


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


# Native state properties of vanilla templates used by declared blocks.
TEMPLATE_NATIVE_PROPS: dict[str, set[str]] = {
    "minecraft:iron_bars": {"east", "north", "south", "west", "waterlogged"},
    "minecraft:oak_fence": {"east", "north", "south", "west", "waterlogged"},
    "minecraft:lantern": {"hanging", "waterlogged"},
}

ACTIVE_LIGHT_LEVELS: dict[str, int] = {
    "electric_lantern": 15,
    "floodlight": 15,
    "coke_oven": 13,
    "blast_furnace": 13,
    "alloy_smelter": 13,
    "furnace_heater": 12,
}


def extract_blockstate_props(bid: str) -> tuple[dict[str, dict[str, object]], dict[str, str], set[str]]:
    """Extract exact Horizon state_properties, default_state, and variant keys from the jar blockstate."""
    import zipfile

    jar = next((p for p in JAR_CANDIDATES if p.is_file()), None)
    if jar is None:
        return {}, {}, set()
    bs_path = f"assets/{NS}/blockstates/{bid}.json"
    with zipfile.ZipFile(jar, "r") as zf:
        if bs_path not in zf.namelist():
            return {}, {}, set()
        bs = json.loads(zf.read(bs_path).decode("utf-8", "replace"))
    prop_vals: dict[str, set[str]] = {}
    if isinstance(bs.get("variants"), dict):
        for vk in bs["variants"]:
            if not vk:
                continue
            for kv in vk.split(","):
                if "=" in kv:
                    pn, pv = kv.split("=", 1)
                    prop_vals.setdefault(pn, set()).add(pv)
    state_props: dict[str, dict[str, object]] = {}
    default_state: dict[str, str] = {}
    for pn in sorted(prop_vals):
        vals = sorted(prop_vals[pn])
        if vals == ["false", "true"]:
            state_props[pn] = {"type": "boolean"}
            default_state[pn] = "false"
        else:
            # Prefer deterministic canonical ordering with north/up first if present.
            ordered = vals
            state_props[pn] = {"type": "enum", "values": ordered}
            default_state[pn] = "north" if "north" in ordered else ("up" if "up" in ordered else ordered[0])
    return state_props, default_state, set(prop_vals.keys())


def main() -> None:
    # Enforce ARR_USE_JAR: never copy upstream PNG/OGG/lang/raw models into mod/assets/.
    # Preserve clean-room MC 26.4.1 items/*.json definitions and regenerate clean-room
    # JSON model overrides that replace NeoForge/IE custom loaders using [[jar]] textures.
    models_dir = ASSETS_DIR / NS / "models"
    items_dir = ASSETS_DIR / NS / "items"
    if models_dir.exists():
        shutil.rmtree(models_dir)
    models_dir.mkdir(parents=True, exist_ok=True)
    items_dir.mkdir(parents=True, exist_ok=True)

    # Clean & regenerate clean-room Horizon declarations + block loot tables.
    if HORIZON_DATA.exists():
        shutil.rmtree(HORIZON_DATA)
    damage_type_dir = MOD_DIR / "data" / NS / "damage_type"
    if damage_type_dir.exists():
        shutil.rmtree(damage_type_dir)
    loot_dir = MOD_DIR / "data" / NS / "loot_table" / "blocks"
    if loot_dir.exists():
        shutil.rmtree(loot_dir)

    tab_items: list[str] = []
    props_count = 0
    mismatches: list[str] = []

    for bid, template, hardness, resistance, sound_block, req_tool, occludes in BLOCKS:
        assert sound_block not in FORBIDDEN_SOUND_GROUPS, f"Invalid sound group {sound_block} for {bid}"
        native_props = TEMPLATE_NATIVE_PROPS.get(template, set())
        state_props, default_state, variant_keys = extract_blockstate_props(bid)
        collide = set(state_props.keys()) & native_props
        if collide:
            mismatches.append(f"{bid}: state_properties {sorted(collide)} collide with {template} native props")
        # Build-time guard: declared state_properties union template native props must cover all variant keys.
        missing_keys = variant_keys - (set(state_props.keys()) | native_props)
        if missing_keys:
            mismatches.append(f"{bid}: missing blockstate variant keys {sorted(missing_keys)}")
        bdecl: dict[str, object] = {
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
        if state_props:
            bdecl["state_properties"] = state_props
            bdecl["default_state"] = default_state
            props_count += 1
        if bid in ACTIVE_LIGHT_LEVELS:
            assert "active" in state_props, f"{bid}: state_light requires active property"
            bdecl["state_light"] = {
                "properties": ["active"],
                "values": {"false": 0, "true": ACTIVE_LIGHT_LEVELS[bid]},
            }
        # Assert default_state and state_light keys are strictly inside declared U native props.
        allowed = set(state_props.keys()) | native_props
        for dk in default_state:
            assert dk in allowed, f"{bid}: default_state key {dk} not in {allowed}"
        if "state_light" in bdecl:
            sl = bdecl["state_light"]
            assert isinstance(sl, dict)
            for lk in sl["properties"]:
                assert lk in allowed, f"{bid}: state_light key {lk} not in {allowed}"
        write_json(HORIZON_DATA / "block" / f"{bid}.json", bdecl)
        write_json(loot_dir / f"{bid}.json", block_loot_table(bid))
        idef_path = items_dir / f"{bid}.json"
        if not idef_path.exists():
            write_json(idef_path, {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}})
        tab_items.append(f"{NS}:{bid}")

    if mismatches:
        raise SystemExit("Blockstate/state_properties mismatches:\n  " + "\n  ".join(mismatches))

    for iid, template, stack_size in ITEMS:
        payload: dict[str, object] = {"template": template}
        if stack_size != 64:
            payload["max_stack_size"] = stack_size
        write_json(HORIZON_DATA / "item" / f"{iid}.json", payload)
        idef_path = items_dir / f"{iid}.json"
        if not idef_path.exists():
            write_json(idef_path, {"model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"}})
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

    clean_models = build_cleanroom_models()
    verify_model_textures_in_jar(clean_models)
    for rel_model, mdata in sorted(clean_models.items()):
        assert "loader" not in mdata, f"Custom loader leaked into clean-room model {rel_model}"
        write_json(models_dir / f"{rel_model}.json", mdata)

    print(
        f"[ARR_USE_JAR] Generated clean-room Horizon declarations: "
        f"{len(BLOCKS)} blocks ({props_count} with state_properties, 0 variant mismatches), "
        f"{len(ITEMS)} items, {len(DAMAGE_TYPES)} damage types, "
        f"{len(BLOCKS)} block loot tables, 1 creative tab, {len(clean_models)} clean-room model overrides. "
        f"Zero upstream PNG/OGG/lang files copied (assets wired via [[jar]] in horizon-mod.toml)."
    )


if __name__ == "__main__":
    main()
