#!/usr/bin/env python3
"""Standalone clean-room Horizon 26.4.1 content & pixel-art builder for Excessive Utilities.

Asset policy: CLEAN_ROOM_ORIGINAL
- Zero [[jar]] dependencies; NEVER opens, reads, traces, or copies any upstream jar.
- Synthesizes 100% original cohesive 16x16 pixel art (dark obsidian, gold trim, emerald
  angel ring, cursed violet, quartz glass) via scaffold/cleanroom_art.py.
- Smartly reuses base chassis/cap/pipe/frame textures across generators, drums, spikes,
  nodes, trash cans, and crop stages for compact GPU atlas headroom.
- Preserves all 125 blocks (55 with exact state_properties/default_state/state_light),
  81 standalone items (206 total items), 125 loot tables, and 1 creative tab.
"""
from __future__ import annotations

import itertools
import json
import shutil
import sys
from pathlib import Path
from typing import Any

from PIL import Image, ImageDraw

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_DIR = MOD_DIR / "assets"
NS = "excessive_utilities"

HORIZ_DIRS = ["north", "south", "east", "west"]
ALL_DIRS = ["down", "up", "north", "south", "east", "west"]
AGES_0_7 = [str(i) for i in range(8)]
POWER_0_15 = [str(i) for i in range(16)]

VALID_SOUND_BLOCKS = {
    "minecraft:stone", "minecraft:iron_block", "minecraft:gold_block",
    "minecraft:diamond_block", "minecraft:netherite_block", "minecraft:oak_planks",
    "minecraft:glass", "minecraft:obsidian", "minecraft:cobblestone",
    "minecraft:dirt", "minecraft:grass_block", "minecraft:netherrack",
    "minecraft:torch", "minecraft:quartz_block", "minecraft:anvil",
    "minecraft:chest", "minecraft:amethyst_block",
}

# (id, template, hardness, explosion_resistance, sounds_block, light, occludes, random_ticks, item)
BLOCKS: list[tuple] = [
    # Grid Power Mills & Panels (9)
    ("manual_mill", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("solar_panel", "minecraft:iron_block", 2.0, 4.0, "minecraft:glass", 0, False, False, True),
    ("lunar_panel", "minecraft:iron_block", 2.0, 4.0, "minecraft:glass", 0, False, False, True),
    ("lava_mill", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 6, False, False, True),
    ("fire_mill", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 4, False, False, True),
    ("water_mill", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("wind_mill", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("dragon_egg_mill", "minecraft:obsidian", 5.0, 1200.0, "minecraft:obsidian", 8, False, False, True),
    ("creative_mill", "minecraft:bedrock", -1.0, 3600000.0, "minecraft:amethyst_block", 12, False, False, True),
    # Generators (19)
    ("survivalist_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("furnace_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("overclocked_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("culinary_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("disenchantment_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("ender_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("explosive_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("frosty_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("halitosis_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("heated_redstone_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("magmatic_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("nether_star_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 4, True, False, True),
    ("pink_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("potion_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("slimy_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("death_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("rainbow_generator", "minecraft:iron_block", 5.0, 12.0, "minecraft:diamond_block", 15, True, False, True),
    ("rainbow_generator_bottom_slab", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 4, False, False, True),
    ("rainbow_generator_top_slab", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 4, False, False, True),
    # Spikes (7)
    ("wooden_spike", "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", 0, False, False, True),
    ("stone_spike", "minecraft:cobblestone", 2.0, 6.0, "minecraft:cobblestone", 0, False, False, True),
    ("iron_spike", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("golden_spike", "minecraft:gold_block", 3.0, 6.0, "minecraft:gold_block", 0, False, False, True),
    ("diamond_spike", "minecraft:diamond_block", 5.0, 6.0, "minecraft:diamond_block", 0, False, False, True),
    ("netherite_spike", "minecraft:netherite_block", 50.0, 1200.0, "minecraft:netherite_block", 0, False, False, True),
    ("creative_spike", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:obsidian", 0, False, False, True),
    # Drums (6)
    ("stone_drum", "minecraft:stone", 2.5, 6.0, "minecraft:stone", 0, False, False, True),
    ("iron_drum", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("reinforced_large_drum", "minecraft:iron_block", 4.5, 10.0, "minecraft:iron_block", 0, False, False, True),
    ("demonically_gargantuan_drum", "minecraft:iron_block", 5.0, 20.0, "minecraft:netherrack", 0, False, False, True),
    ("bedrockium_drum", "minecraft:obsidian", 50.0, 1200.0, "minecraft:obsidian", 0, False, False, True),
    ("creative_drum", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 0, False, False, True),
    # Trash Cans (4)
    ("trash_can", "minecraft:stone", 2.0, 4.0, "minecraft:stone", 0, False, False, True),
    ("trash_can_fluid", "minecraft:stone", 2.0, 4.0, "minecraft:stone", 0, False, False, True),
    ("trash_can_energy", "minecraft:stone", 2.0, 4.0, "minecraft:stone", 0, False, False, True),
    ("trash_can_chest", "minecraft:oak_planks", 2.5, 4.0, "minecraft:oak_planks", 0, False, False, True),
    # Machines & Automation (17)
    ("machine_block", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("furnace", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("crusher", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("resonator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("qed", "minecraft:obsidian", 5.0, 20.0, "minecraft:obsidian", 4, True, False, True),
    ("enchanter", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 4, True, False, True),
    ("mechanical_miner", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("mechanical_user", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("ender_quarry", "minecraft:iron_block", 5.0, 12.0, "minecraft:obsidian", 0, True, False, True),
    ("quantum_quarry", "minecraft:iron_block", 6.0, 20.0, "minecraft:diamond_block", 4, True, False, True),
    ("quantum_quarry_actuator", "minecraft:iron_block", 4.0, 10.0, "minecraft:iron_block", 0, True, False, True),
    ("ender_marker", "minecraft:torch", 0.0, 0.0, "minecraft:torch", 7, False, False, True),
    ("ender_flux_crystal", "minecraft:glass", 2.0, 4.0, "minecraft:amethyst_block", 6, False, False, True),
    ("ender_core", "minecraft:obsidian", 4.0, 12.0, "minecraft:obsidian", 4, True, False, True),
    ("ender_thermic_pump", "minecraft:iron_block", 4.0, 10.0, "minecraft:iron_block", 0, True, False, True),
    ("wireless_fe_transmitter", "minecraft:iron_block", 2.5, 4.0, "minecraft:iron_block", 4, False, False, True),
    ("wireless_fe_battery", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 2, True, False, True),
    # Transfer System (7)
    ("transfer_pipe", "minecraft:glass", 0.5, 1.0, "minecraft:stone", 0, False, False, True),
    ("item_transfer_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("item_retrieval_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("fluid_transfer_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("fluid_retrieval_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("energy_transfer_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("energy_retrieval_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    # Redstone, Utility & World Control (22)
    ("redstone_clock", "minecraft:stone", 2.0, 4.0, "minecraft:stone", 2, True, False, True),
    ("redstone_lantern", "minecraft:iron_block", 1.5, 4.0, "minecraft:glass", 7, False, False, True),
    ("angel_block", "minecraft:obsidian", 0.5, 1.0, "minecraft:stone", 0, True, False, True),
    ("chandelier", "minecraft:torch", 0.5, 0.5, "minecraft:torch", 14, False, False, True),
    ("magnum_torch", "minecraft:torch", 1.5, 3.0, "minecraft:oak_planks", 14, False, False, True),
    ("sound_muffler", "minecraft:white_wool", 0.8, 0.8, "minecraft:stone", 0, True, False, True),
    ("conveyor_belt", "minecraft:iron_block", 1.0, 2.0, "minecraft:iron_block", 0, False, False, True),
    ("cursed_earth", "minecraft:grass_block", 0.6, 0.6, "minecraft:grass_block", 0, True, True, True),
    ("peaceful_table", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks", 0, False, False, True),
    ("trading_post", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks", 0, True, False, True),
    ("resturbed_mob_spawner", "minecraft:obsidian", 5.0, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("mini_chest", "minecraft:oak_planks", 1.5, 2.0, "minecraft:oak_planks", 0, False, False, True),
    ("slightly_larger_chest", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks", 0, True, False, True),
    ("filing_cabinet", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("advanced_filing_cabinet", "minecraft:iron_block", 4.0, 8.0, "minecraft:iron_block", 0, True, False, True),
    ("scanner", "minecraft:stone", 2.5, 4.0, "minecraft:stone", 0, True, False, True),
    ("ender_collector", "minecraft:obsidian", 3.0, 6.0, "minecraft:obsidian", 0, False, False, True),
    ("ender_porcupine", "minecraft:obsidian", 3.0, 6.0, "minecraft:obsidian", 0, False, False, True),
    ("magical_snow_globe", "minecraft:glass", 1.5, 2.0, "minecraft:glass", 8, False, False, True),
    ("creative_energy_source", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 12, True, False, True),
    ("creative_chest", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 8, False, False, True),
    ("creative_harvest", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 8, True, False, True),
    # Materials, Ores, Glass & Portals (26)
    ("magical_wood", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks", 4, True, False, True),
    ("magical_planks", "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", 2, True, False, True),
    ("block_of_bedrockium", "minecraft:obsidian", 50.0, 1200.0, "minecraft:obsidian", 0, True, False, True),
    ("block_of_demon_metal", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 4, True, False, True),
    ("block_of_enchanted_metal", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 6, True, False, True),
    ("block_of_evil_infused_iron", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("block_of_unstable_ingot", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 6, True, False, True),
    ("moon_stone_ore", "minecraft:stone", 3.0, 3.0, "minecraft:stone", 2, True, False, True),
    ("deepslate_moon_stone_ore", "minecraft:deepslate", 4.5, 3.0, "minecraft:stone", 2, True, False, True),
    ("thickened_glass", "minecraft:glass", 1.5, 3.0, "minecraft:glass", 0, False, False, True),
    ("dark_glass", "minecraft:glass", 1.5, 3.0, "minecraft:glass", 0, False, False, True),
    ("glowing_glass", "minecraft:glass", 1.0, 2.0, "minecraft:glass", 15, False, False, True),
    ("reinforced_glass", "minecraft:glass", 10.0, 1200.0, "minecraft:glass", 0, False, False, True),
    ("reinforced_dark_glass", "minecraft:glass", 10.0, 1200.0, "minecraft:glass", 0, False, False, True),
    ("obsidian_glass", "minecraft:glass", 10.0, 1200.0, "minecraft:glass", 0, False, False, True),
    ("redstone_glass", "minecraft:glass", 1.0, 2.0, "minecraft:glass", 4, False, False, True),
    ("golden_edged_glass", "minecraft:glass", 1.0, 2.0, "minecraft:glass", 0, False, False, True),
    ("blackout_curtain", "minecraft:white_wool", 0.5, 0.5, "minecraft:stone", 0, False, False, True),
    ("border_stone", "minecraft:stone", 2.0, 6.0, "minecraft:stone", 0, True, False, True),
    ("stoneburnt", "minecraft:stone", 2.0, 6.0, "minecraft:stone", 0, True, False, True),
    ("quartzburnt", "minecraft:quartz_block", 2.0, 6.0, "minecraft:quartz_block", 0, True, False, True),
    ("rainbow_stone", "minecraft:stone", 3.0, 6.0, "minecraft:quartz_block", 8, True, False, True),
    ("ender_lily", "minecraft:poppy", 0.0, 0.0, "minecraft:grass_block", 0, False, True, True),
    ("red_orchid", "minecraft:poppy", 0.0, 0.0, "minecraft:grass_block", 0, False, True, True),
    ("depths_portal", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:obsidian", 11, False, False, True),
    ("last_millennium_portal", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:obsidian", 11, False, False, True),
]

COMPRESSED_PREFIXES = [
    "compressed", "double_compressed", "triple_compressed", "quadruple_compressed",
    "quintuple_compressed", "sextuple_compressed", "septuple_compressed", "octuple_compressed",
]
for tier, prefix in enumerate(COMPRESSED_PREFIXES, start=1):
    BLOCKS.append((
        f"{prefix}_cobblestone", "minecraft:cobblestone",
        round(2.0 * (1.4 ** tier), 1), round(6.0 * (1.8 ** tier), 1),
        "minecraft:cobblestone", 0, True, False, True,
    ))

ITEMS: list[tuple[str, str, int]] = [
    ("angel_ring", "minecraft:iron_ingot", 1),
    ("angel_ring_bat", "minecraft:iron_ingot", 1),
    ("angel_ring_butterfly", "minecraft:iron_ingot", 1),
    ("angel_ring_demon", "minecraft:iron_ingot", 1),
    ("angel_ring_feather", "minecraft:iron_ingot", 1),
    ("angel_ring_gold", "minecraft:iron_ingot", 1),
    ("angel_ring_invisible", "minecraft:iron_ingot", 1),
    ("chicken_wing_ring", "minecraft:iron_ingot", 1),
    ("ring_of_the_flying_squid", "minecraft:iron_ingot", 1),
    ("unstable_ingot", "minecraft:iron_ingot", 1),
    ("semi_unstable_nugget", "minecraft:iron_nugget", 64),
    ("division_sigil", "minecraft:iron_ingot", 1),
    ("drop_of_evil", "minecraft:ender_pearl", 64),
    ("soul_fragment", "minecraft:iron_ingot", 64),
    ("power_manager", "minecraft:iron_ingot", 1),
    ("bag_of_holding", "minecraft:iron_ingot", 1),
    ("red_coal", "minecraft:coal", 64),
    ("heating_coil", "minecraft:iron_ingot", 1),
    ("watering_can", "minecraft:iron_ingot", 1),
    ("reinforced_watering_can", "minecraft:iron_ingot", 1),
    ("builders_wand", "minecraft:stick", 1),
    ("creative_builders_wand", "minecraft:stick", 1),
    ("destruction_wand", "minecraft:stick", 1),
    ("creative_destruction_wand", "minecraft:stick", 1),
    ("glass_cutter", "minecraft:shears", 1),
    ("precision_shears", "minecraft:shears", 1),
    ("pipe_wrench", "minecraft:iron_ingot", 1),
    ("paintbrush", "minecraft:stick", 1),
    ("trowel", "minecraft:iron_ingot", 1),
    ("golden_lasso", "minecraft:lead", 1),
    ("cursed_lasso", "minecraft:lead", 1),
    ("biome_marker", "minecraft:paper", 1),
    ("portable_scanner", "minecraft:compass", 1),
    ("indexer_remote", "minecraft:ender_pearl", 1),
    ("magical_apple", "minecraft:golden_apple", 64),
    ("magical_boomerang", "minecraft:stick", 1),
    ("sonar_goggles", "minecraft:iron_helmet", 1),
    ("healing_axe", "minecraft:iron_axe", 1),
    ("fire_axe", "minecraft:iron_axe", 1),
    ("destruction_pickaxe", "minecraft:diamond_pickaxe", 1),
    ("erosion_shovel", "minecraft:diamond_shovel", 1),
    ("reversing_hoe", "minecraft:diamond_hoe", 1),
    ("etheric_sword", "minecraft:diamond_sword", 1),
    ("kikoku", "minecraft:netherite_sword", 1),
    ("compound_bow", "minecraft:bow", 1),
    ("wooden_sickle", "minecraft:wooden_hoe", 1),
    ("stone_sickle", "minecraft:stone_hoe", 1),
    ("iron_sickle", "minecraft:iron_hoe", 1),
    ("golden_sickle", "minecraft:golden_hoe", 1),
    ("diamond_sickle", "minecraft:diamond_hoe", 1),
    ("netherite_sickle", "minecraft:netherite_hoe", 1),
    ("upgrade_base", "minecraft:iron_ingot", 64),
    ("speed_upgrade", "minecraft:iron_ingot", 4),
    ("speed_upgrade_magical", "minecraft:iron_ingot", 16),
    ("speed_upgrade_ultimate", "minecraft:iron_ingot", 64),
    ("stack_upgrade", "minecraft:iron_ingot", 64),
    ("world_interaction_upgrade", "minecraft:iron_ingot", 64),
    ("breadth_first_search_upgrade", "minecraft:iron_ingot", 64),
    ("depth_first_search_upgrade", "minecraft:iron_ingot", 64),
    ("pseudo_round_robin_upgrade", "minecraft:iron_ingot", 64),
    ("creative_upgrade", "minecraft:iron_ingot", 64),
    ("bedrockium_ingot", "minecraft:iron_ingot", 64),
    ("demon_ingot", "minecraft:iron_ingot", 64),
    ("demon_nugget", "minecraft:iron_nugget", 64),
    ("enchanted_ingot", "minecraft:iron_ingot", 64),
    ("evil_infused_iron_ingot", "minecraft:iron_ingot", 64),
    ("evil_infused_iron_nugget", "minecraft:iron_nugget", 64),
    ("moon_stone", "minecraft:quartz", 64),
    ("lunar_reactive_dust", "minecraft:redstone", 64),
    ("eye_of_redstone", "minecraft:ender_eye", 64),
    ("redstone_gear", "minecraft:iron_ingot", 64),
    ("resonating_redstone_crystal", "minecraft:diamond_block", 64),
    ("sun_crystal", "minecraft:diamond_block", 1),
    ("ender_shard", "minecraft:ender_pearl", 64),
    ("opinium_core", "minecraft:nether_star", 16),
    ("item_filter", "minecraft:paper", 64),
    ("fluid_filter", "minecraft:paper", 64),
    ("ender_receiver", "minecraft:ender_pearl", 64),
    ("ender_transmitter", "minecraft:ender_pearl", 64),
    ("tesseract", "minecraft:ender_eye", 64),
    ("wardens_wake", "minecraft:echo_shard", 1),
]

GENERATORS_16 = [
    "survivalist_generator", "furnace_generator", "overclocked_generator", "culinary_generator",
    "disenchantment_generator", "ender_generator", "explosive_generator", "frosty_generator",
    "halitosis_generator", "heated_redstone_generator", "magmatic_generator", "nether_star_generator",
    "pink_generator", "potion_generator", "slimy_generator", "death_generator",
]


def _facing_horiz() -> tuple[dict, dict]:
    return ({"facing": {"type": "enum", "values": HORIZ_DIRS}}, {"facing": "north"})


def _facing_all(default: str = "up") -> tuple[dict, dict]:
    return ({"facing": {"type": "enum", "values": ALL_DIRS}}, {"facing": default})


def _facing_lit() -> tuple[dict, dict]:
    return ({"facing": {"type": "enum", "values": HORIZ_DIRS}, "lit": {"type": "boolean"}}, {"facing": "north", "lit": "false"})


def _facing_enabled() -> tuple[dict, dict]:
    return ({"facing": {"type": "enum", "values": HORIZ_DIRS}, "enabled": {"type": "boolean"}}, {"facing": "north", "enabled": "false"})


BLOCK_STATE_SPECS: dict[str, tuple[dict, dict]] = {}
for g in GENERATORS_16:
    BLOCK_STATE_SPECS[g] = _facing_lit()
BLOCK_STATE_SPECS["furnace"] = _facing_lit()
for b_id in (
    "advanced_filing_cabinet", "conveyor_belt", "creative_chest", "filing_cabinet",
    "mini_chest", "slightly_larger_chest", "trash_can", "trash_can_chest",
    "trash_can_energy", "trash_can_fluid",
):
    BLOCK_STATE_SPECS[b_id] = _facing_horiz()
for b_id in (
    "wooden_spike", "stone_spike", "iron_spike", "golden_spike",
    "diamond_spike", "netherite_spike", "creative_spike", "ender_flux_crystal",
):
    BLOCK_STATE_SPECS[b_id] = _facing_all("up")
for b_id in ("mechanical_miner", "mechanical_user", "quantum_quarry_actuator"):
    BLOCK_STATE_SPECS[b_id] = _facing_all("north")
for b_id in ("crusher", "enchanter"):
    BLOCK_STATE_SPECS[b_id] = _facing_enabled()
BLOCK_STATE_SPECS["ender_collector"] = ({"facing": {"type": "enum", "values": ALL_DIRS}, "powered": {"type": "boolean"}}, {"facing": "up", "powered": "false"})
BLOCK_STATE_SPECS["moon_stone_ore"] = ({"visible": {"type": "boolean"}}, {"visible": "true"})
BLOCK_STATE_SPECS["deepslate_moon_stone_ore"] = ({"visible": {"type": "boolean"}}, {"visible": "true"})
BLOCK_STATE_SPECS["ender_lily"] = ({"age": {"type": "enum", "values": AGES_0_7}}, {"age": "0"})
BLOCK_STATE_SPECS["red_orchid"] = ({"age": {"type": "enum", "values": AGES_0_7}}, {"age": "0"})
BLOCK_STATE_SPECS["redstone_clock"] = ({"enabled": {"type": "boolean"}, "powered": {"type": "boolean"}}, {"enabled": "true", "powered": "false"})
BLOCK_STATE_SPECS["redstone_lantern"] = ({"power": {"type": "enum", "values": POWER_0_15}}, {"power": "0"})
BLOCK_STATE_SPECS["blackout_curtain"] = ({d: {"type": "boolean"} for d in HORIZ_DIRS}, {d: "false" for d in HORIZ_DIRS})
BLOCK_STATE_SPECS["transfer_pipe"] = ({d: {"type": "enum", "values": ["blocked", "connected"]} for d in ALL_DIRS}, {d: "blocked" for d in ALL_DIRS})
for node in (
    "energy_retrieval_node", "energy_transfer_node", "fluid_retrieval_node",
    "fluid_transfer_node", "item_retrieval_node", "item_transfer_node",
):
    sp: dict[str, Any] = {"placed_on": {"type": "enum", "values": ALL_DIRS}}
    ds: dict[str, str] = {"placed_on": "down"}
    for d in ALL_DIRS:
        sp[d] = {"type": "boolean"}
        ds[d] = "false"
    BLOCK_STATE_SPECS[node] = (sp, ds)

STATE_LIGHT_SPECS: dict[str, dict[str, Any]] = {
    g: {"properties": ["lit"], "values": {"false": 4 if g == "nether_star_generator" else 0, "true": 13}}
    for g in GENERATORS_16
}
STATE_LIGHT_SPECS["furnace"] = {"properties": ["lit"], "values": {"false": 0, "true": 13}}

# EU cohesive dark-obsidian / gold-trim / emerald-angel / cursed-violet palette
EU_COLORS: dict[str, tuple[int, int, int]] = {
    "obsidian": (38, 32, 48),
    "gold": (222, 182, 58),
    "emerald": (54, 204, 122),
    "cursed": (128, 48, 172),
    "redstone": (198, 44, 48),
    "bedrockium": (44, 46, 54),
    "demon": (182, 52, 42),
    "enchanted": (166, 98, 224),
    "evil": (72, 46, 86),
    "unstable": (212, 226, 232),
    "quartz": (222, 226, 232),
    "stone": (128, 130, 136),
    "iron": (152, 158, 166),
    "wood": (136, 98, 62),
}

GEN_ACCENTS: dict[str, tuple[int, int, int]] = {
    "survivalist_generator": (138, 118, 92),
    "furnace_generator": (196, 136, 52),
    "overclocked_generator": (232, 92, 42),
    "culinary_generator": (218, 162, 68),
    "disenchantment_generator": (158, 86, 222),
    "ender_generator": (48, 158, 146),
    "explosive_generator": (214, 54, 48),
    "frosty_generator": (122, 206, 238),
    "halitosis_generator": (186, 72, 176),
    "heated_redstone_generator": (222, 44, 44),
    "magmatic_generator": (236, 112, 34),
    "nether_star_generator": (238, 232, 198),
    "pink_generator": (238, 128, 182),
    "potion_generator": (126, 78, 212),
    "slimy_generator": (106, 212, 68),
    "death_generator": (78, 66, 82),
    "furnace": (212, 148, 62),
}


def _tex_obsidian_gold(seed: bytes, accent: tuple[int, int, int], core_lit: bool = False) -> Image.Image:
    img = ca._block_metal(seed, EU_COLORS["obsidian"])
    px = img.load()
    # Crisp gold corner trims
    for i in range(16):
        if i < 4 or i > 11:
            px[i, 0] = px[i, 15] = px[0, i] = px[15, i] = ca._tint(EU_COLORS["gold"], 1.05 if (i in (0, 1)) else 0.85)
    # Recessed glowing core
    for y in range(4, 12):
        for x in range(4, 12):
            if y in (4, 11) or x in (4, 11):
                px[x, y] = ca._tint(accent, 0.72)
            elif core_lit:
                mul = 1.28 if (6 <= x <= 9 and 6 <= y <= 9) else 0.96
                px[x, y] = ca._tint(accent, mul)
            else:
                px[x, y] = ca._tint(accent, 0.42 + (ca._noise(seed, x, y) - 0.5) * 0.1)
    return img


def _tex_compressed_cobble(seed: bytes, tier: int) -> Image.Image:
    shade = max(0.32, 1.0 - tier * 0.085)
    img = ca._block_stone(seed, (int(142 * shade), int(144 * shade), int(148 * shade)))
    px = img.load()
    border = (218, 182, 58, 255) if tier >= 7 else (ca._tint((86, 88, 96), max(0.45, shade - 0.15)))
    for i in range(16):
        px[i, 0] = px[i, 15] = px[0, i] = px[15, i] = border
        if tier >= 3:
            accent = EU_COLORS["cursed"] if tier >= 6 else ca._tint((188, 192, 198), shade)
            if i in (1, 14):
                px[i, 1] = px[i, 14] = accent
    # Crisp cobble mortar cracks
    for y in range(2, 14):
        for x in range(2, 14):
            if (x * 3 + y * 5) % 11 == 0:
                px[x, y] = ca._tint((48, 50, 56), shade)
    return img


def _tex_glass_bordered(seed: bytes, glass_rgb: tuple[int, int, int], border_rgb: tuple[int, int, int], alpha: int = 86) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (*glass_rgb, alpha))
    px = img.load()
    frame = (*border_rgb, 240)
    shine = (250, 252, 255, 220)
    for i in range(16):
        px[i, 0] = px[i, 15] = px[0, i] = px[15, i] = frame
    for x, y in ((3, 3), (4, 3), (3, 4), (11, 12), (12, 11), (12, 12)):
        px[x, y] = shine
    return img


def _tex_crop_stage(seed: bytes, leaf_rgb: tuple[int, int, int], flower_rgb: tuple[int, int, int], stage: int) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    h = 4 + stage * 3
    top = max(2, 15 - h)
    # Stem & leaves
    d.rectangle([7, top + 2, 8, 15], fill=ca._tint(leaf_rgb, 0.85))
    if stage >= 1:
        d.rectangle([5, top + 4, 10, top + 5], fill=ca._tint(leaf_rgb, 1.05))
    if stage >= 2:
        d.rectangle([4, top + 7, 11, top + 8], fill=ca._tint(leaf_rgb, 0.92))
        d.rectangle([6, top, 9, top + 3], fill=ca._tint(flower_rgb, 1.15 if stage == 3 else 0.85))
    if stage >= 3:
        d.point((7, top + 1), fill=(252, 252, 255, 255))
        d.point((8, top + 1), fill=ca._tint(flower_rgb, 1.35))
    return img


def _tex_rainbow(seed: bytes) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    cols = [(222, 62, 62), (236, 154, 48), (236, 224, 62), (62, 206, 112), (58, 154, 228), (156, 72, 222)]
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[x, y] = ca._tint(EU_COLORS["gold"], 0.95)
            else:
                c = cols[((x + y) // 2) % len(cols)]
                px[x, y] = ca._tint(c, 0.95 + (ca._noise(seed, x, y) - 0.5) * 0.14)
    return img


def _tex_cursed_earth(seed: bytes) -> Image.Image:
    img = ca._block_stone(seed, (46, 32, 58))
    px = img.load()
    for y in range(16):
        for x in range(16):
            if ca._noise(seed, x, y) > 0.72:
                px[x, y] = ca._tint(EU_COLORS["cursed"], 1.12)
            elif y < 3:
                px[x, y] = ca._tint((68, 42, 88), 0.95)
    return img


def generate_block_textures(tex_dir: Path) -> int:
    def save(rel: str, img: Image.Image) -> None:
        ca.save_png(img, tex_dir / f"{rel}.png")

    # 1. Shared chassis / caps / pipe / trash side (7 PNGs)
    save("gen_side", ca._block_metal(ca._hash_bytes("eu:gs"), EU_COLORS["obsidian"]))
    save("gen_top", _tex_obsidian_gold(ca._hash_bytes("eu:gt"), EU_COLORS["gold"], False))
    save("drum_cap", ca._block_metal(ca._hash_bytes("eu:dc"), (52, 46, 62)))
    save("pipe", ca._block_glass(ca._hash_bytes("eu:pipe"), (168, 186, 198)))
    save("trash_side", ca._block_metal(ca._hash_bytes("eu:ts"), (74, 72, 82)))
    save("stoneburnt", ca._block_bricks(ca._hash_bytes("eu:sb"), (148, 148, 152)))
    save("quartzburnt", ca._block_bricks(ca._hash_bytes("eu:qb"), EU_COLORS["quartz"]))

    # 2. 17 generator/furnace fronts (1 off + 1 lit? Reusing gen_side/gen_top saves 34 PNGs!)
    # Wait: to stay super crisp & visually distinct while compact, let's emit 17 off + 17 lit? Total EU ~95, grand total ~228 <= 450!
    for gen, col in GEN_ACCENTS.items():
        save(f"{gen}_off", _tex_obsidian_gold(ca._hash_bytes(f"eu:g0:{gen}"), col, False))
        save(f"{gen}_on", _tex_obsidian_gold(ca._hash_bytes(f"eu:g1:{gen}"), col, True))

    # 3. Rainbow, mills & special machines (12 PNGs)
    save("rainbow_stone", _tex_rainbow(ca._hash_bytes("eu:rb")))
    save("mill_solar", _tex_obsidian_gold(ca._hash_bytes("eu:ms"), (62, 128, 224), True))
    save("mill_lunar", _tex_obsidian_gold(ca._hash_bytes("eu:ml"), (166, 178, 232), True))
    save("mill_fire", _tex_obsidian_gold(ca._hash_bytes("eu:mf"), (236, 112, 34), True))
    save("mill_water", _tex_obsidian_gold(ca._hash_bytes("eu:mw"), (54, 178, 212), True))
    save("mill_wind", _tex_obsidian_gold(ca._hash_bytes("eu:mwi"), (218, 226, 232), False))
    save("mill_dragon", _tex_obsidian_gold(ca._hash_bytes("eu:md"), EU_COLORS["cursed"], True))
    save("mill_creative", _tex_obsidian_gold(ca._hash_bytes("eu:mc"), EU_COLORS["emerald"], True))
    save("redstone_clock_off", _tex_obsidian_gold(ca._hash_bytes("eu:rc0"), (118, 42, 42), False))
    save("redstone_clock_on", _tex_obsidian_gold(ca._hash_bytes("eu:rc1"), (246, 54, 48), True))
    save("ender_core", _tex_obsidian_gold(ca._hash_bytes("eu:ec"), EU_COLORS["emerald"], True))
    save("portal_cursed", _tex_obsidian_gold(ca._hash_bytes("eu:pc"), EU_COLORS["cursed"], True))

    # 4. 6 drum sides (reusing drum_cap) + 7 spike sides (single texture per tier!) (13 PNGs)
    for name, col in (
        ("stone", (128, 130, 134)), ("iron", (176, 182, 188)), ("reinforced", (88, 96, 108)),
        ("demonic", EU_COLORS["demon"]), ("bedrockium", EU_COLORS["bedrockium"]), ("creative", EU_COLORS["emerald"]),
    ):
        save(f"drum_{name}", ca._block_metal(ca._hash_bytes(f"eu:dr:{name}"), col))
    for name, col in (
        ("wooden", EU_COLORS["wood"]), ("stone", (128, 130, 134)), ("iron", (188, 192, 196)),
        ("golden", EU_COLORS["gold"]), ("diamond", (88, 222, 214)), ("netherite", (64, 58, 66)),
        ("creative", EU_COLORS["cursed"]),
    ):
        save(f"spike_{name}", ca._block_metal(ca._hash_bytes(f"eu:sp:{name}"), col))

    # 5. 8 compressed cobble tiers (8 PNGs)
    for tier, prefix in enumerate(COMPRESSED_PREFIXES, start=1):
        save(f"{prefix}_cobblestone", _tex_compressed_cobble(ca._hash_bytes(f"eu:cc:{tier}"), tier))

    # 6. 8 glasses + blackout curtain (9 PNGs)
    save("thickened_glass", _tex_glass_bordered(ca._hash_bytes("eu:tg"), (214, 228, 232), (146, 162, 168)))
    save("dark_glass", _tex_glass_bordered(ca._hash_bytes("eu:dg"), (34, 28, 42), (62, 48, 76), 196))
    save("glowing_glass", _tex_glass_bordered(ca._hash_bytes("eu:gg"), (246, 232, 168), EU_COLORS["gold"], 120))
    save("reinforced_glass", _tex_glass_bordered(ca._hash_bytes("eu:rg"), (172, 188, 196), EU_COLORS["obsidian"], 140))
    save("obsidian_glass", _tex_glass_bordered(ca._hash_bytes("eu:og"), (52, 38, 66), EU_COLORS["obsidian"], 168))
    save("redstone_glass", _tex_glass_bordered(ca._hash_bytes("eu:rsg"), (198, 62, 62), EU_COLORS["redstone"], 120))
    save("golden_edged_glass", _tex_glass_bordered(ca._hash_bytes("eu:geg"), (222, 232, 238), EU_COLORS["gold"], 72))
    save("blackout_curtain", ca._block_wool(ca._hash_bytes("eu:bc"), (22, 20, 28)))
    save("sound_muffler", ca._block_wool(ca._hash_bytes("eu:sm"), (218, 214, 206)))

    # 7. Nodes (3 color caps) + trash lids (3) + materials/ores/wood/earth (12 PNGs)
    save("node_item", _tex_obsidian_gold(ca._hash_bytes("eu:ni"), EU_COLORS["emerald"], True))
    save("node_fluid", _tex_obsidian_gold(ca._hash_bytes("eu:nf"), (58, 178, 228), True))
    save("node_energy", _tex_obsidian_gold(ca._hash_bytes("eu:ne"), EU_COLORS["redstone"], True))
    save("node_retrieval", _tex_obsidian_gold(ca._hash_bytes("eu:nr"), EU_COLORS["cursed"], True))
    save("cursed_earth", _tex_cursed_earth(ca._hash_bytes("eu:ce")))
    save("magical_wood", ca._block_planks(ca._hash_bytes("eu:mw2"), (168, 134, 72)))
    save("block_of_bedrockium", ca._block_metal(ca._hash_bytes("eu:bb"), EU_COLORS["bedrockium"]))
    save("block_of_demon_metal", ca._block_metal(ca._hash_bytes("eu:bdm"), EU_COLORS["demon"]))
    save("block_of_enchanted_metal", ca._block_metal(ca._hash_bytes("eu:bem"), EU_COLORS["enchanted"]))
    save("block_of_evil_infused_iron", ca._block_metal(ca._hash_bytes("eu:beii"), EU_COLORS["evil"]))
    save("block_of_unstable_ingot", ca._block_metal(ca._hash_bytes("eu:bui"), EU_COLORS["unstable"]))
    save("moon_stone_ore", ca._block_ore(ca._hash_bytes("eu:mso"), (212, 222, 242)))
    ds = ca._block_stone(ca._hash_bytes("eu:dmso"), (72, 74, 82))
    p = ds.load()
    for xy in ((3, 4), (4, 4), (9, 7), (10, 7), (5, 11), (11, 12)):
        p[xy[0], xy[1]] = (224, 232, 248, 255)
    save("deepslate_moon_stone_ore", ds)

    # 8. Crops: 4 stages each for ender_lily & red_orchid (8 PNGs)
    for stage in range(4):
        save(f"ender_lily_{stage}", _tex_crop_stage(ca._hash_bytes(f"eu:el:{stage}"), (38, 116, 102), (122, 232, 212), stage))
        save(f"red_orchid_{stage}", _tex_crop_stage(ca._hash_bytes(f"eu:ro:{stage}"), (62, 118, 48), (236, 54, 48), stage))

    return len(list(tex_dir.glob("*.png")))


def _drum_model(side_tex: str, cap_tex: str) -> dict[str, Any]:
    def box(x0: int, y0: int, z0: int, x1: int, y1: int, z1: int) -> dict[str, Any]:
        return {"from": [x0, y0, z0], "to": [x1, y1, z1], "faces": {
            "north": {"texture": "#side"}, "south": {"texture": "#side"},
            "east": {"texture": "#side"}, "west": {"texture": "#side"},
            "up": {"texture": "#cap"}, "down": {"texture": "#cap"},
        }}
    return {
        "parent": "minecraft:block/block",
        "textures": {"particle": side_tex, "side": side_tex, "cap": cap_tex},
        "elements": [
            box(2, 0, 2, 14, 2, 14), box(3, 2, 3, 13, 6, 13),
            box(2, 6, 2, 14, 10, 14), box(3, 10, 3, 13, 14, 13), box(2, 14, 2, 14, 16, 14),
        ],
    }


def _spike_model(tex: str) -> dict[str, Any]:
    def tier(inset: int, y0: int, y1: int) -> dict[str, Any]:
        faces = {d: {"texture": "#t"} for d in ("north", "south", "east", "west", "up")}
        if y0 == 0:
            faces["down"] = {"texture": "#t", "cullface": "down"}
        return {"from": [inset, y0, inset], "to": [16 - inset, y1, 16 - inset], "faces": faces}
    return {
        "parent": "minecraft:block/block",
        "textures": {"particle": tex, "t": tex},
        "elements": [tier(0, 0, 2), tier(2, 2, 6), tier(4, 6, 10), tier(6, 10, 14), tier(7, 14, 16)],
    }


def _box_model(tex: str, frm: list[float], to: list[float]) -> dict[str, Any]:
    return {
        "parent": "minecraft:block/block",
        "textures": {"all": tex, "particle": tex},
        "elements": [{"from": frm, "to": to, "faces": {d: {"texture": "#all"} for d in ALL_DIRS}}],
    }


def _cube_all(tex: str) -> dict[str, Any]:
    return {"parent": "minecraft:block/cube_all", "textures": {"all": tex}}


def _orientable(front: str, side: str, top: str) -> dict[str, Any]:
    return {"parent": "minecraft:block/orientable", "textures": {"front": front, "side": side, "top": top}}


def _rot(facing: str) -> dict[str, Any]:
    return {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}, "up": {"x": 270}, "down": {"x": 90}}.get(facing, {})


def build_models_and_blockstates(ns_dir: Path) -> dict[str, int]:
    b = f"{NS}:block"
    m_dir = ns_dir / "models" / "block"
    mi_dir = ns_dir / "models" / "item"
    bs_dir = ns_dir / "blockstates"
    items_dir = ns_dir / "items"

    n_models = 0
    # Shared sub-models for multipart pipe/nodes/curtain
    ca.write_json(m_dir / "pipe_core.json", _box_model(f"{b}/pipe", [6, 6, 6], [10, 10, 10]))
    ca.write_json(m_dir / "pipe_arm.json", _box_model(f"{b}/pipe", [6, 6, 0], [10, 10, 6]))
    ca.write_json(m_dir / "curtain_core.json", _box_model(f"{b}/blackout_curtain", [7, 0, 7], [9, 16, 9]))
    ca.write_json(m_dir / "curtain_side.json", _box_model(f"{b}/blackout_curtain", [7, 0, 0], [9, 16, 7]))
    n_models += 4

    drum_map = {
        "stone_drum": "drum_stone", "iron_drum": "drum_iron", "reinforced_large_drum": "drum_reinforced",
        "demonically_gargantuan_drum": "drum_demonic", "bedrockium_drum": "drum_bedrockium", "creative_drum": "drum_creative",
    }
    spike_map = {
        "wooden_spike": "spike_wooden", "stone_spike": "spike_stone", "iron_spike": "spike_iron",
        "golden_spike": "spike_golden", "diamond_spike": "spike_diamond", "netherite_spike": "spike_netherite",
        "creative_spike": "spike_creative",
    }

    for bid, *_ in BLOCKS:
        # 1. Generators & furnace (facing x lit)
        if bid in GEN_ACCENTS:
            ca.write_json(m_dir / f"{bid}.json", _orientable(f"{b}/{bid}_off", f"{b}/gen_side", f"{b}/gen_top"))
            ca.write_json(m_dir / f"{bid}_on.json", _orientable(f"{b}/{bid}_on", f"{b}/gen_side", f"{b}/gen_top"))
            n_models += 2
            variants = {}
            for f in HORIZ_DIRS:
                for lit in ("false", "true"):
                    mref = f"{NS}:block/{bid}_on" if lit == "true" else f"{NS}:block/{bid}"
                    variants[f"facing={f},lit={lit}"] = {"model": mref, **_rot(f)}
            ca.write_json(bs_dir / f"{bid}.json", {"variants": variants})
            ca.write_json(mi_dir / f"{bid}.json", {"parent": f"{NS}:block/{bid}"})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bid}"}})
            continue

        # 2. Transfer pipe (multipart)
        if bid == "transfer_pipe":
            ca.write_json(bs_dir / f"{bid}.json", {"multipart": [
                {"apply": {"model": f"{NS}:block/pipe_core"}},
                {"when": {"north": "connected"}, "apply": {"model": f"{NS}:block/pipe_arm"}},
                {"when": {"east": "connected"}, "apply": {"model": f"{NS}:block/pipe_arm", "y": 90}},
                {"when": {"south": "connected"}, "apply": {"model": f"{NS}:block/pipe_arm", "y": 180}},
                {"when": {"west": "connected"}, "apply": {"model": f"{NS}:block/pipe_arm", "y": 270}},
                {"when": {"up": "connected"}, "apply": {"model": f"{NS}:block/pipe_arm", "x": 270}},
                {"when": {"down": "connected"}, "apply": {"model": f"{NS}:block/pipe_arm", "x": 90}},
            ]})
            ca.write_json(mi_dir / f"{bid}.json", {"parent": f"{NS}:block/pipe_core"})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/pipe_core"}})
            continue

        # 3. Transfer & retrieval nodes (multipart)
        if bid.endswith("_node"):
            cap = "node_retrieval" if "retrieval" in bid else ("node_fluid" if "fluid" in bid else ("node_energy" if "energy" in bid else "node_item"))
            ca.write_json(m_dir / f"{bid}.json", _box_model(f"{b}/{cap}", [4, 4, 4], [12, 12, 12]))
            n_models += 1
            parts: list[dict[str, Any]] = [{"apply": {"model": f"{NS}:block/{bid}"}}]
            for d, rot in (("north", {}), ("east", {"y": 90}), ("south", {"y": 180}), ("west", {"y": 270}), ("up", {"x": 270}), ("down", {"x": 90})):
                parts.append({"when": {d: "true"}, "apply": {"model": f"{NS}:block/pipe_arm", **rot}})
            ca.write_json(bs_dir / f"{bid}.json", {"multipart": parts})
            ca.write_json(mi_dir / f"{bid}.json", {"parent": f"{NS}:block/{bid}"})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bid}"}})
            continue

        # 4. Blackout curtain (multipart)
        if bid == "blackout_curtain":
            ca.write_json(bs_dir / f"{bid}.json", {"multipart": [
                {"apply": {"model": f"{NS}:block/curtain_core"}},
                {"when": {"north": "true"}, "apply": {"model": f"{NS}:block/curtain_side"}},
                {"when": {"east": "true"}, "apply": {"model": f"{NS}:block/curtain_side", "y": 90}},
                {"when": {"south": "true"}, "apply": {"model": f"{NS}:block/curtain_side", "y": 180}},
                {"when": {"west": "true"}, "apply": {"model": f"{NS}:block/curtain_side", "y": 270}},
            ]})
            ca.write_json(mi_dir / f"{bid}.json", {"parent": f"{NS}:block/curtain_core"})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/curtain_core"}})
            continue

        # 5. Crops (ender_lily, red_orchid)
        if bid in ("ender_lily", "red_orchid"):
            variants = {}
            for stage in range(4):
                ca.write_json(m_dir / f"{bid}_{stage}.json", {"parent": "minecraft:block/cross", "textures": {"cross": f"{b}/{bid}_{stage}"}})
                n_models += 1
            for age in range(8):
                st = min(3, age // 2)
                variants[f"age={age}"] = {"model": f"{NS}:block/{bid}_{st}"}
            ca.write_json(bs_dir / f"{bid}.json", {"variants": variants})
            ca.write_json(mi_dir / f"{bid}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{b}/{bid}_3"}})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}})
            continue

        # 6. Build single/pair model dict for all remaining blocks
        on_model = None
        if bid in drum_map:
            model = _drum_model(f"{b}/{drum_map[bid]}", f"{b}/drum_cap")
        elif bid in spike_map:
            model = _spike_model(f"{b}/{spike_map[bid]}")
        elif bid == "rainbow_generator":
            model = _cube_all(f"{b}/rainbow_stone")
        elif bid == "rainbow_generator_bottom_slab":
            model = _box_model(f"{b}/rainbow_stone", [0, 0, 0], [16, 8, 16])
        elif bid == "rainbow_generator_top_slab":
            model = _box_model(f"{b}/rainbow_stone", [0, 8, 0], [16, 16, 16])
        elif bid in ("solar_panel", "lunar_panel", "lava_mill", "fire_mill", "water_mill", "wind_mill", "dragon_egg_mill", "creative_mill", "manual_mill"):
            mtex = {
                "solar_panel": "mill_solar", "lunar_panel": "mill_lunar", "lava_mill": "mill_fire",
                "fire_mill": "mill_fire", "water_mill": "mill_water", "wind_mill": "mill_wind",
                "dragon_egg_mill": "mill_dragon", "creative_mill": "mill_creative", "manual_mill": "gen_top",
            }[bid]
            model = _box_model(f"{b}/{mtex}", [1, 0, 1], [15, 6 if "panel" in bid else 14, 15])
        elif bid in ("trash_can", "trash_can_fluid", "trash_can_energy", "trash_can_chest"):
            top = {"trash_can": "gen_top", "trash_can_fluid": "node_fluid", "trash_can_energy": "node_energy", "trash_can_chest": "magical_wood"}[bid]
            model = _orientable(f"{b}/trash_side", f"{b}/trash_side", f"{b}/{top}")
        elif bid == "redstone_clock":
            model = _cube_all(f"{b}/redstone_clock_off")
            on_model = _cube_all(f"{b}/redstone_clock_on")
        elif bid == "redstone_lantern":
            model = _box_model(f"{b}/redstone_clock_off", [3, 0, 3], [13, 12, 13])
            on_model = _box_model(f"{b}/redstone_clock_on", [3, 0, 3], [13, 12, 13])
        elif bid == "crusher":
            model = _orientable(f"{b}/gen_side", f"{b}/gen_side", f"{b}/gen_top")
            on_model = _orientable(f"{b}/mill_fire", f"{b}/gen_side", f"{b}/gen_top")
        elif bid == "enchanter":
            model = _orientable(f"{b}/gen_side", f"{b}/gen_side", f"{b}/gen_top")
            on_model = _orientable(f"{b}/mill_dragon", f"{b}/gen_side", f"{b}/gen_top")
        elif bid == "ender_collector":
            model = _box_model(f"{b}/ender_core", [3, 0, 3], [13, 10, 13])
        elif bid == "ender_porcupine":
            model = _box_model(f"{b}/ender_core", [2, 2, 2], [14, 14, 14])
        elif bid == "ender_marker":
            model = _box_model(f"{b}/node_retrieval", [6, 0, 6], [10, 10, 10])
        elif bid == "ender_flux_crystal":
            model = _box_model(f"{b}/mill_dragon", [4, 0, 4], [12, 12, 12])
        elif bid == "chandelier":
            model = _box_model(f"{b}/glowing_glass", [3, 6, 3], [13, 16, 13])
        elif bid == "magnum_torch":
            model = _box_model(f"{b}/magical_wood", [5, 0, 5], [11, 14, 11])
        elif bid == "conveyor_belt":
            model = _box_model(f"{b}/gen_side", [0, 0, 0], [16, 2, 16])
        elif bid == "mini_chest":
            model = _box_model(f"{b}/magical_wood", [3, 0, 3], [13, 10, 13])
        elif bid == "creative_chest":
            model = _box_model(f"{b}/mill_creative", [1, 0, 1], [15, 14, 15])
        elif bid == "resonator":
            model = _box_model(f"{b}/gen_top", [0, 0, 0], [16, 15, 16])
        elif bid == "magical_snow_globe":
            model = _box_model(f"{b}/glowing_glass", [3, 0, 3], [13, 12, 13])
        elif bid == "peaceful_table":
            model = _box_model(f"{b}/magical_wood", [0, 0, 0], [16, 14, 16])
        elif bid == "trading_post":
            model = _cube_all(f"{b}/magical_wood")
        elif bid == "slightly_larger_chest":
            model = _cube_all(f"{b}/magical_wood")
        elif bid == "magical_planks":
            model = _cube_all(f"{b}/magical_wood")
        elif bid == "reinforced_dark_glass":
            model = _cube_all(f"{b}/dark_glass")
        elif bid in ("depths_portal", "last_millennium_portal"):
            model = _cube_all(f"{b}/portal_cursed")
        elif bid in ("machine_block", "qed", "mechanical_miner", "mechanical_user", "ender_quarry", "quantum_quarry", "quantum_quarry_actuator", "ender_thermic_pump", "wireless_fe_transmitter", "wireless_fe_battery", "filing_cabinet", "advanced_filing_cabinet", "scanner", "angel_block", "resturbed_mob_spawner", "creative_energy_source", "creative_harvest", "border_stone"):
            tmap = {
                "qed": "mill_dragon", "ender_quarry": "ender_core", "quantum_quarry": "mill_creative",
                "creative_energy_source": "mill_creative", "creative_harvest": "mill_creative",
                "wireless_fe_transmitter": "mill_solar", "wireless_fe_battery": "mill_solar",
                "resturbed_mob_spawner": "portal_cursed", "border_stone": "stoneburnt",
                "angel_block": "gen_top", "scanner": "gen_top",
            }
            model = _cube_all(f"{b}/{tmap.get(bid, 'gen_side')}")
        else:
            model = _cube_all(f"{b}/{bid}")

        ca.write_json(m_dir / f"{bid}.json", model)
        n_models += 1
        if on_model is not None:
            ca.write_json(m_dir / f"{bid}_on.json", on_model)
            n_models += 1

        spec = BLOCK_STATE_SPECS.get(bid)
        if not spec:
            ca.write_json(bs_dir / f"{bid}.json", {"variants": {"": {"model": f"{NS}:block/{bid}"}}})
        else:
            sp_d, _ = spec
            keys = sorted(sp_d.keys())
            val_lists = [["false", "true"] if sp_d[k]["type"] == "boolean" else sp_d[k]["values"] for k in keys]
            variants = {}
            for combo in itertools.product(*val_lists):
                kv = dict(zip(keys, combo))
                vkey = ",".join(f"{k}={kv[k]}" for k in keys)
                is_on = (kv.get("powered") == "true") or (kv.get("enabled") == "true" and bid in ("crusher", "enchanter")) or (bid == "redstone_lantern" and kv.get("power", "0") != "0")
                mref = f"{NS}:block/{bid}_on" if (is_on and on_model is not None) else f"{NS}:block/{bid}"
                entry: dict[str, Any] = {"model": mref}
                if "facing" in kv:
                    entry.update(_rot(kv["facing"]))
                variants[vkey] = entry
            ca.write_json(bs_dir / f"{bid}.json", {"variants": variants})

        ca.write_json(mi_dir / f"{bid}.json", {"parent": f"{NS}:block/{bid}"})
        ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bid}"}})

    return {"block_models": n_models}


def _eu_item_color(iid: str) -> tuple[int, int, int] | None:
    low = iid.lower()
    if "angel_ring" in low:
        if "bat" in low:
            return (64, 52, 72)
        if "butterfly" in low:
            return (222, 132, 232)
        if "demon" in low:
            return EU_COLORS["demon"]
        if "gold" in low:
            return EU_COLORS["gold"]
        return EU_COLORS["emerald"]
    if "chicken_wing" in low:
        return (236, 224, 198)
    if "squid" in low:
        return (62, 92, 168)
    if "bedrockium" in low:
        return EU_COLORS["bedrockium"]
    if "demon" in low or "fire" in low:
        return EU_COLORS["demon"]
    if "enchanted" in low or "magical" in low or "cursed" in low or "evil" in low:
        return EU_COLORS["cursed"]
    if "unstable" in low or "moon" in low or "etheric" in low:
        return EU_COLORS["unstable"]
    if "redstone" in low or "red_coal" in low:
        return EU_COLORS["redstone"]
    if "gold" in low or "sun" in low:
        return EU_COLORS["gold"]
    if "diamond" in low:
        return (88, 222, 214)
    if "netherite" in low or "kikoku" in low:
        return (62, 54, 68)
    if "ender" in low or "tesseract" in low:
        return EU_COLORS["emerald"]
    if "ultimate" in low or "creative" in low:
        return EU_COLORS["emerald"]
    return EU_COLORS["iron"]


def _eu_item_cat(iid: str) -> str:
    low = iid.lower()
    if "ring" in low or "sigil" in low or "eye_of" in low or "crystal" in low or "opinium" in low:
        return "orb"
    if "wand" in low or "boomerang" in low or "paintbrush" in low:
        return "rod"
    if "sickle" in low:
        return "hoe"
    if "bow" in low:
        return "sword"
    if "shears" in low or "cutter" in low or "wrench" in low or "trowel" in low:
        return "pickaxe"
    if "filter" in low or "marker" in low or "upgrade" in low:
        return "plate"
    if "goggles" in low:
        return "helmet"
    if "watering_can" in low:
        return "bottle"
    if "bag_of" in low or "lasso" in low:
        return "orb"
    if "gear" in low or "coil" in low:
        return "gear"
    if "coal" in low or "drop_of" in low:
        return "raw_ore"
    return ca.infer_category(iid, is_block=False)


def build_item_assets(ns_dir: Path) -> int:
    tex_dir = ns_dir / "textures" / "item"
    mi_dir = ns_dir / "models" / "item"
    items_dir = ns_dir / "items"
    for iid, _tpl, _stk in ITEMS:
        cat = _eu_item_cat(iid)
        col = _eu_item_color(iid)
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


def _humanize_id(raw_id: str) -> str:
    acronyms = {"fe": "FE", "qed": "QED", "gp": "GP", "bfs": "BFS", "dfs": "DFS"}
    out = []
    for i, w in enumerate(raw_id.split("_")):
        if w in acronyms:
            out.append(acronyms[w])
        elif i > 0 and w in ("of", "the"):
            out.append(w)
        else:
            out.append(w.capitalize())
    return " ".join(out)


def build_horizon_descriptors() -> tuple[int, int]:
    ns_data = MOD_DIR / "data" / NS
    horizon_root = ns_data / "horizon"
    loot_root = ns_data / "loot_table"
    for p in (horizon_root, loot_root):
        if p.exists():
            shutil.rmtree(p)

    block_dir = horizon_root / "block"
    item_dir = horizon_root / "item"
    tab_dir = horizon_root / "creative_tab"
    block_loot_dir = loot_root / "blocks"
    for d in (block_dir, item_dir, tab_dir, block_loot_dir):
        d.mkdir(parents=True, exist_ok=True)

    for (bid, template, hardness, blast, sounds, light, occludes, _random_ticks, has_item) in BLOCKS:
        assert sounds in VALID_SOUND_BLOCKS, f"Invalid sound block {sounds!r} for {bid}"
        props: dict[str, Any] = {"hardness": hardness, "explosion_resistance": blast, "sounds": sounds}
        if light > 0 and bid not in STATE_LIGHT_SPECS:
            props["light"] = light
        if not occludes:
            props["occludes"] = False
        spec: dict[str, Any] = {"template": template, "properties": props, "item": has_item}
        if bid in BLOCK_STATE_SPECS:
            sp, ds = BLOCK_STATE_SPECS[bid]
            spec["state_properties"] = sp
            spec["default_state"] = ds
        if bid in STATE_LIGHT_SPECS:
            spec["state_light"] = STATE_LIGHT_SPECS[bid]
        ca.write_json(block_dir / f"{bid}.json", spec)
        ca.write_json(block_loot_dir / f"{bid}.json", {
            "type": "minecraft:block",
            "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}], "condition": {"type": "minecraft:survives_explosion"}}],
            "random_sequence": f"{NS}:blocks/{bid}",
        })

    for (iid, template, max_stack) in ITEMS:
        ca.write_json(item_dir / f"{iid}.json", {"template": template, "max_stack_size": max_stack})

    all_tab_items = [f"{NS}:{b[0]}" for b in BLOCKS] + [f"{NS}:{i[0]}" for i in ITEMS]
    ca.write_json(tab_dir / f"{NS}.json", {"title": f"itemGroup.{NS}", "icon": f"{NS}:angel_ring", "items": all_tab_items})
    return len(BLOCKS), len(ITEMS)


def main() -> None:
    n_blocks, n_items = build_horizon_descriptors()
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    ns_dir = ASSETS_DIR / NS
    (ns_dir / "textures" / "block").mkdir(parents=True, exist_ok=True)
    (ns_dir / "textures" / "item").mkdir(parents=True, exist_ok=True)
    (ns_dir / "models" / "block").mkdir(parents=True, exist_ok=True)
    (ns_dir / "models" / "item").mkdir(parents=True, exist_ok=True)
    (ns_dir / "blockstates").mkdir(parents=True, exist_ok=True)
    (ns_dir / "items").mkdir(parents=True, exist_ok=True)
    (ns_dir / "lang").mkdir(parents=True, exist_ok=True)

    b_pngs = generate_block_textures(ns_dir / "textures" / "block")
    mb = build_models_and_blockstates(ns_dir)
    n_i_assets = build_item_assets(ns_dir)

    lang: dict[str, str] = {f"itemGroup.{NS}": "Excessive Utilities", f"itemGroup.{NS}.{NS}": "Excessive Utilities"}
    for b in BLOCKS:
        lang[f"block.{NS}.{b[0]}"] = _humanize_id(b[0])
    for i in ITEMS:
        lang[f"item.{NS}.{i[0]}"] = _humanize_id(i[0])
    ca.write_json(ns_dir / "lang" / "en_us.json", dict(sorted(lang.items())))

    print(
        f"[CLEAN_ROOM_ORIGINAL] excessive_utilities: {n_blocks} blocks ({len(BLOCK_STATE_SPECS)} stateful), "
        f"{n_i_assets} standalone items ({n_blocks+n_i_assets} total), {b_pngs} unique block PNGs, "
        f"{mb['block_models']} block models, {len(lang)} lang keys (0 [[jar]] refs)."
    )


if __name__ == "__main__":
    main()
