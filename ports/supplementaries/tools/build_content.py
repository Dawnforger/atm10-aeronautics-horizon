#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registry declarations, recipes, loot tables,
tags, and clean-room asset overrides for Supplementaries (`supplementaries`).

Asset policy: CLEAN_ROOM_ORIGINAL
- Synthesizes 100% original 16x16 RGBA pixel art (60 block PNGs + 18 item PNGs)
  using scaffold/cleanroom_art.py and bespoke clean-room procedural shaders.
- Emits local clean-room blockstates, models (including rope/rope_up/rope_down/
  rope_connection/rope_knot and crank_base/crank_handle_0..15), MC 26.4.1
  items/*.json, lang/en_us.json, and assets/minecraft/atlases/blocks.json.
- Zero [[jar]] references and zero upstream ARR bytes.
- Every `"sounds"` field in `horizon/block/*.json` uses a real vanilla block ID.
"""
from __future__ import annotations

import json
import math
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "supplementaries"

FACING_6 = ["north", "east", "south", "west", "up", "down"]
FACING_4 = ["north", "east", "south", "west"]
AXIS_3 = ["x", "y", "z"]
FACE_3 = ["ceiling", "floor", "wall"]
BOOL_2 = ["false", "true"]
POWER_16 = [str(i) for i in range(16)]
LAYERS_8 = [str(i) for i in range(1, 9)]
WINDING_3 = ["chain", "none", "rope"]
TOPPING_5 = ["chocolate", "honey", "jam", "none", "syrup"]

# (id, template, hardness, resistance, sounds_block_id, requires_tool, occludes, light)
# Every `sounds_block_id` is a real vanilla block ID (never a sound-group name).
# Templates are chosen so template properties NEVER conflict with upstream blockstate properties.
BLOCKS: list[tuple[str, str, float, float, str, bool, bool, int]] = [
    # Redstone & Mechanical
    ("hourglass", "minecraft:glass", 0.5, 0.5, "minecraft:glass", False, False, 0),
    ("clock_block", "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", False, False, 0),
    ("speaker_block", "minecraft:oak_planks", 1.5, 3.0, "minecraft:oak_planks", False, True, 0),
    ("bellows", "minecraft:oak_planks", 1.5, 2.5, "minecraft:oak_planks", False, False, 0),
    ("spring_launcher", "minecraft:piston", 2.0, 3.0, "minecraft:iron_block", True, False, 0),
    ("turn_table", "minecraft:stone", 2.0, 3.0, "minecraft:stone", True, True, 0),
    ("pulley_block", "minecraft:oak_planks", 1.5, 2.5, "minecraft:oak_planks", False, True, 0),
    ("rope", "minecraft:glass", 0.2, 0.2, "minecraft:white_wool", False, False, 0),
    ("lock_block", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", True, True, 0),
    ("safe", "minecraft:iron_block", 4.0, 12.0, "minecraft:netherite_block", True, False, 0),
    ("crank", "minecraft:glass", 0.5, 0.5, "minecraft:oak_planks", False, False, 0),
    ("relayer", "minecraft:stone", 1.5, 3.0, "minecraft:stone", True, True, 0),
    ("cog_block", "minecraft:copper_block", 2.0, 3.0, "minecraft:copper_block", True, True, 0),
    ("redstone_illuminator", "minecraft:stone", 0.3, 0.3, "minecraft:glass", False, True, 0),
    ("wind_vane", "minecraft:glass", 1.5, 3.0, "minecraft:iron_block", True, False, 0),
    ("enderman_head", "minecraft:glass", 1.0, 1.0, "minecraft:stone", False, False, 0),
    # Traps & Lighting
    ("bamboo_spikes", "minecraft:glass", 1.5, 1.5, "minecraft:bamboo_block", False, False, 0),
    ("sconce", "minecraft:torch", 0.0, 0.0, "minecraft:iron_block", False, False, 0),
    ("sconce_soul", "minecraft:soul_torch", 0.0, 0.0, "minecraft:iron_block", False, False, 0),
    ("sconce_glow", "minecraft:torch", 0.0, 0.0, "minecraft:iron_block", False, False, 0),
    ("sconce_green", "minecraft:torch", 0.0, 0.0, "minecraft:copper_block", False, False, 0),
    ("sconce_ender", "minecraft:soul_torch", 0.0, 0.0, "minecraft:iron_block", False, False, 0),
    ("sconce_lever", "minecraft:glass", 0.5, 0.5, "minecraft:iron_block", False, False, 0),
    # Storage, Display & Decoration
    ("jar", "minecraft:glass", 0.5, 0.5, "minecraft:glass", False, False, 0),
    ("cage", "minecraft:glass", 1.5, 3.0, "minecraft:iron_block", True, False, 0),
    ("globe", "minecraft:glass", 1.5, 2.0, "minecraft:oak_planks", False, False, 0),
    ("globe_sepia", "minecraft:glass", 1.5, 2.0, "minecraft:oak_planks", False, False, 0),
    ("pedestal", "minecraft:stone", 2.0, 6.0, "minecraft:stone", True, False, 0),
    ("notice_board", "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", False, True, 0),
    ("item_shelf", "minecraft:oak_planks", 0.8, 0.8, "minecraft:oak_planks", False, False, 0),
    ("urn", "minecraft:terracotta", 0.6, 0.6, "minecraft:decorated_pot", False, False, 0),
    ("ash", "minecraft:sand", 0.2, 0.2, "minecraft:sand", False, False, 0),
    ("soap_block", "minecraft:white_wool", 0.6, 0.6, "minecraft:slime_block", False, True, 0),
    ("sugar_cube", "minecraft:sand", 0.5, 0.5, "minecraft:sand", False, True, 0),
    ("feather_block", "minecraft:white_wool", 0.4, 0.4, "minecraft:white_wool", False, True, 0),
    ("bubble_block", "minecraft:glass", 0.05, 0.05, "minecraft:slime_block", False, False, 0),
    ("flax_block", "minecraft:oak_planks", 0.5, 0.5, "minecraft:hay_block", False, True, 0),
    ("fodder", "minecraft:glass", 0.5, 0.5, "minecraft:hay_block", False, False, 0),
    ("daub", "minecraft:terracotta", 1.5, 3.0, "minecraft:terracotta", False, True, 0),
    ("timber_frame", "minecraft:oak_planks", 1.0, 1.5, "minecraft:oak_planks", False, False, 0),
    ("stone_tile", "minecraft:stone_bricks", 2.0, 6.0, "minecraft:stone_bricks", True, True, 0),
    ("ash_bricks", "minecraft:bricks", 2.0, 6.0, "minecraft:bricks", True, True, 0),
    ("lapis_bricks", "minecraft:stone_bricks", 2.5, 6.0, "minecraft:lapis_block", True, True, 0),
    ("blackstone_tile", "minecraft:polished_blackstone_bricks", 2.0, 6.0, "minecraft:polished_blackstone_bricks", True, True, 0),
    ("checker_block", "minecraft:quartz_block", 1.5, 6.0, "minecraft:stone", True, True, 0),
    ("fine_wood", "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", False, True, 0),
    ("gold_bars", "minecraft:iron_bars", 3.0, 6.0, "minecraft:gold_block", True, False, 0),
    ("gold_door", "minecraft:iron_door", 3.0, 6.0, "minecraft:gold_block", True, False, 0),
    ("gold_trapdoor", "minecraft:iron_trapdoor", 3.0, 6.0, "minecraft:gold_block", True, False, 0),
    ("netherite_door", "minecraft:iron_door", 5.0, 1200.0, "minecraft:netherite_block", True, False, 0),
    ("netherite_trapdoor", "minecraft:iron_trapdoor", 5.0, 1200.0, "minecraft:netherite_block", True, False, 0),
    ("iron_gate", "minecraft:oak_fence_gate", 3.5, 6.0, "minecraft:iron_block", True, False, 0),
    ("gold_gate", "minecraft:oak_fence_gate", 3.0, 6.0, "minecraft:gold_block", True, False, 0),
    ("planter", "minecraft:terracotta", 1.5, 3.0, "minecraft:terracotta", False, False, 0),
    ("flower_box", "minecraft:oak_planks", 1.0, 1.5, "minecraft:oak_planks", False, False, 0),
    ("blackboard", "minecraft:oak_planks", 1.5, 2.0, "minecraft:stone", False, False, 0),
    ("doormat", "minecraft:white_wool", 0.5, 0.5, "minecraft:white_wool", False, False, 0),
    ("pancake", "minecraft:white_wool", 0.2, 0.2, "minecraft:white_wool", False, False, 0),
    ("sack", "minecraft:white_wool", 0.8, 0.8, "minecraft:white_wool", False, False, 0),
    ("present", "minecraft:white_wool", 0.6, 0.6, "minecraft:white_wool", False, False, 0),
]


def enum_prop(values: list[str]) -> dict[str, object]:
    return {"type": "enum", "values": values}


# Exact state_properties + default_state matching upstream blockstates (no silent fallback cubes).
BLOCK_STATE_DEFS: dict[str, tuple[dict[str, dict[str, object]], dict[str, str]]] = {
    "hourglass": ({"facing": enum_prop(FACING_6)}, {"facing": "up"}),
    "clock_block": ({"facing": enum_prop(FACING_4), "two_faced": enum_prop(BOOL_2)}, {"facing": "north", "two_faced": "false"}),
    "speaker_block": ({"facing": enum_prop(FACING_4), "ye_olde": enum_prop(BOOL_2)}, {"facing": "north", "ye_olde": "false"}),
    "turn_table": (
        {"facing": enum_prop(FACING_6), "inverted": enum_prop(BOOL_2), "rotating": enum_prop(BOOL_2)},
        {"facing": "up", "inverted": "false", "rotating": "false"},
    ),
    "pulley_block": (
        {"axis": enum_prop(AXIS_3), "flipped": enum_prop(BOOL_2), "winding": enum_prop(WINDING_3)},
        {"axis": "x", "flipped": "false", "winding": "none"},
    ),
    "rope": (
        {
            "knot": enum_prop(BOOL_2),
            "north": enum_prop(BOOL_2),
            "east": enum_prop(BOOL_2),
            "south": enum_prop(BOOL_2),
            "west": enum_prop(BOOL_2),
            "up": enum_prop(BOOL_2),
            "down": enum_prop(BOOL_2),
        },
        {
            "knot": "false",
            "north": "false",
            "east": "false",
            "south": "false",
            "west": "false",
            "up": "true",
            "down": "true",
        },
    ),
    "safe": ({"facing": enum_prop(FACING_4), "open": enum_prop(BOOL_2)}, {"facing": "north", "open": "false"}),
    "crank": ({"facing": enum_prop(FACING_6), "power": enum_prop(POWER_16)}, {"facing": "up", "power": "0"}),
    "relayer": ({"facing": enum_prop(FACING_6), "powered": enum_prop(BOOL_2)}, {"facing": "north", "powered": "false"}),
    "cog_block": ({"power": enum_prop(POWER_16)}, {"power": "0"}),
    "redstone_illuminator": ({"power": enum_prop(POWER_16)}, {"power": "0"}),
    "bamboo_spikes": ({"facing": enum_prop(FACING_6), "tipped": enum_prop(BOOL_2)}, {"facing": "up", "tipped": "false"}),
    "sconce": ({"lit": enum_prop(BOOL_2)}, {"lit": "true"}),
    "sconce_soul": ({"lit": enum_prop(BOOL_2)}, {"lit": "true"}),
    "sconce_glow": ({"lit": enum_prop(BOOL_2)}, {"lit": "true"}),
    "sconce_green": ({"lit": enum_prop(BOOL_2)}, {"lit": "true"}),
    "sconce_ender": ({"lit": enum_prop(BOOL_2)}, {"lit": "true"}),
    "sconce_lever": (
        {"lit": enum_prop(BOOL_2), "facing": enum_prop(FACING_4), "powered": enum_prop(BOOL_2)},
        {"lit": "true", "facing": "north", "powered": "false"},
    ),
    "globe": ({"facing": enum_prop(FACING_4)}, {"facing": "north"}),
    "globe_sepia": ({"facing": enum_prop(FACING_4)}, {"facing": "north"}),
    "pedestal": ({"up": enum_prop(BOOL_2), "down": enum_prop(BOOL_2)}, {"up": "false", "down": "false"}),
    "notice_board": ({"facing": enum_prop(FACING_4), "has_book": enum_prop(BOOL_2)}, {"facing": "north", "has_book": "false"}),
    "item_shelf": ({"facing": enum_prop(FACING_4)}, {"facing": "north"}),
    "ash": ({"layers": enum_prop(LAYERS_8)}, {"layers": "1"}),
    "flax_block": ({"facing": enum_prop(FACING_6)}, {"facing": "up"}),
    "fodder": ({"layers": enum_prop(LAYERS_8)}, {"layers": "8"}),
    "timber_frame": ({"has_block": enum_prop(BOOL_2)}, {"has_block": "false"}),
    "fine_wood": ({"axis": enum_prop(AXIS_3)}, {"axis": "y"}),
    "planter": ({"extended": enum_prop(BOOL_2)}, {"extended": "false"}),
    "flower_box": ({"facing": enum_prop(FACING_4), "face": enum_prop(FACE_3)}, {"facing": "north", "face": "wall"}),
    "blackboard": ({"facing": enum_prop(FACING_4)}, {"facing": "north"}),
    "doormat": ({"facing": enum_prop(FACING_4)}, {"facing": "north"}),
    "pancake": ({"pancakes": enum_prop(LAYERS_8), "topping": enum_prop(TOPPING_5)}, {"pancakes": "1", "topping": "none"}),
    "sack": ({"open": enum_prop(BOOL_2)}, {"open": "false"}),
    "present": ({"packed": enum_prop(BOOL_2)}, {"packed": "false"}),
}

# Per-state light emission (`state_light`), matching upstream block light behavior.
BLOCK_STATE_LIGHT: dict[str, dict[str, object]] = {
    "redstone_illuminator": {
        "properties": ["power"],
        "values": {str(p): 15 - p for p in range(16)},
    },
    "sconce": {"properties": ["lit"], "values": {"false": 0, "true": 14}},
    "sconce_soul": {"properties": ["lit"], "values": {"false": 0, "true": 10}},
    "sconce_glow": {"properties": ["lit"], "values": {"false": 0, "true": 15}},
    "sconce_green": {"properties": ["lit"], "values": {"false": 0, "true": 12}},
    "sconce_ender": {"properties": ["lit"], "values": {"false": 0, "true": 13}},
    "sconce_lever": {"properties": ["lit"], "values": {"false": 0, "true": 14}},
}

# Blocks whose `light_emission` hook drives dynamic light from block entity state.
DYNAMIC_LIGHT_BLOCKS = {"hourglass"}

# (id, template, max_stack_size)
ITEMS: list[tuple[str, str, int]] = [
    ("wrench", "minecraft:stick", 1),
    ("soap", "minecraft:clay_ball", 64),
    ("key", "minecraft:iron_nugget", 1),
    ("bomb", "minecraft:snowball", 16),
    ("bomb_blue", "minecraft:snowball", 16),
    ("flute", "minecraft:bamboo", 1),
    ("bubble_blower", "minecraft:stick", 1),
    ("confetti_popper", "minecraft:firework_rocket", 16),
    ("speedometer", "minecraft:clock", 1),
    ("altimeter", "minecraft:compass", 1),
    ("rope_arrow", "minecraft:arrow", 64),
    ("quiver", "minecraft:bundle", 1),
    ("slingshot", "minecraft:bow", 1),
    ("candy", "minecraft:cookie", 64),
    ("flax", "minecraft:wheat", 64),
    ("flax_seeds", "minecraft:wheat_seeds", 64),
    ("flint_shard", "minecraft:flint", 64),
    ("antique_ink", "minecraft:ink_sac", 64),
]

# Clean-room crafting recipes matching Vanilla+ themes (no upstream JSON copied).
SHAPED_RECIPES: list[tuple[str, list[str], dict[str, str], str, int]] = [
    ("hourglass", [" G ", " I ", " G "], {"G": "minecraft:glass", "I": "minecraft:gold_ingot"}, f"{NS}:hourglass", 1),
    ("clock_block", ["III", "ICI", "PPP"], {"I": "minecraft:iron_ingot", "C": "minecraft:clock", "P": "minecraft:oak_planks"}, f"{NS}:clock_block", 1),
    ("speaker_block", ["PPP", "PNP", "PIP"], {"P": "minecraft:oak_planks", "N": "minecraft:note_block", "I": "minecraft:iron_ingot"}, f"{NS}:speaker_block", 1),
    ("bellows", ["PPP", "L L", "PPP"], {"P": "minecraft:oak_planks", "L": "minecraft:leather"}, f"{NS}:bellows", 1),
    ("spring_launcher", ["S", "P", "R"], {"S": "minecraft:slime_block", "P": "minecraft:piston", "R": "minecraft:redstone"}, f"{NS}:spring_launcher", 1),
    ("turn_table", ["PPP", "CRC", "CCC"], {"P": "minecraft:oak_planks", "C": "minecraft:cobblestone", "R": "minecraft:redstone"}, f"{NS}:turn_table", 1),
    ("pulley_block", ["PSP", "P P", "PSP"], {"P": "minecraft:oak_planks", "S": "minecraft:string"}, f"{NS}:pulley_block", 1),
    ("rope", ["S", "S", "S"], {"S": "minecraft:string"}, f"{NS}:rope", 3),
    ("lock_block", ["III", "IRI", "III"], {"I": "minecraft:iron_ingot", "R": "minecraft:redstone"}, f"{NS}:lock_block", 1),
    ("safe", ["NIN", "I I", "NIN"], {"N": "minecraft:netherite_ingot", "I": "minecraft:iron_block"}, f"{NS}:safe", 1),
    ("crank", ["S", "P"], {"S": "minecraft:stick", "P": "minecraft:oak_planks"}, f"{NS}:crank", 1),
    ("relayer", ["CCC", "RQR", "CCC"], {"C": "minecraft:cobblestone", "R": "minecraft:redstone", "Q": "minecraft:quartz"}, f"{NS}:relayer", 1),
    ("cog_block", [" C ", "CRC", " C "], {"C": "minecraft:copper_ingot", "R": "minecraft:redstone"}, f"{NS}:cog_block", 4),
    ("redstone_illuminator", [" G ", "GRG", " G "], {"G": "minecraft:glowstone_dust", "R": "minecraft:redstone_lamp"}, f"{NS}:redstone_illuminator", 1),
    ("wind_vane", [" I ", "III", " I "], {"I": "minecraft:iron_ingot"}, f"{NS}:wind_vane", 1),
    ("bamboo_spikes", ["B B", "B B", "PPP"], {"B": "minecraft:bamboo", "P": "minecraft:oak_planks"}, f"{NS}:bamboo_spikes", 2),
    ("sconce", [" N ", "NTN", " N "], {"N": "minecraft:iron_nugget", "T": "minecraft:torch"}, f"{NS}:sconce", 2),
    ("sconce_soul", [" N ", "NTN", " N "], {"N": "minecraft:iron_nugget", "T": "minecraft:soul_torch"}, f"{NS}:sconce_soul", 2),
    ("sconce_lever", ["S", "L"], {"S": f"{NS}:sconce", "L": "minecraft:lever"}, f"{NS}:sconce_lever", 1),
    ("jar", [" P ", "G G", "GGG"], {"P": "minecraft:oak_planks", "G": "minecraft:glass"}, f"{NS}:jar", 1),
    ("cage", ["BBB", "B B", "BBB"], {"B": "minecraft:iron_bars"}, f"{NS}:cage", 1),
    ("globe", [" P ", "PGP", " I "], {"P": "minecraft:paper", "G": "minecraft:gold_ingot", "I": "minecraft:iron_ingot"}, f"{NS}:globe", 1),
    ("pedestal", [" S ", " S ", "SSS"], {"S": "minecraft:stone_bricks"}, f"{NS}:pedestal", 1),
    ("notice_board", ["PPP", "PBP", "PPP"], {"P": "minecraft:oak_planks", "B": "minecraft:book"}, f"{NS}:notice_board", 1),
    ("item_shelf", ["PPP", "S S"], {"P": "minecraft:oak_slab", "S": "minecraft:stick"}, f"{NS}:item_shelf", 2),
    ("urn", ["C C", "C C", " C "], {"C": "minecraft:brick"}, f"{NS}:urn", 1),
    ("soap_block", ["SSS", "SSS", "SSS"], {"S": f"{NS}:soap"}, f"{NS}:soap_block", 1),
    ("sugar_cube", ["SSS", "SSS", "SSS"], {"S": "minecraft:sugar"}, f"{NS}:sugar_cube", 1),
    ("feather_block", ["FFF", "FFF", "FFF"], {"F": "minecraft:feather"}, f"{NS}:feather_block", 1),
    ("flax_block", ["FFF", "FFF", "FFF"], {"F": f"{NS}:flax"}, f"{NS}:flax_block", 1),
    ("fodder", ["WW", "WW"], {"W": "minecraft:wheat"}, f"{NS}:fodder", 4),
    ("daub", [" C ", "CWC", " C "], {"C": "minecraft:clay_ball", "W": "minecraft:wheat"}, f"{NS}:daub", 4),
    ("timber_frame", [" S ", "S S", " S "], {"S": "minecraft:stick"}, f"{NS}:timber_frame", 4),
    ("stone_tile", ["SS", "SS"], {"S": "minecraft:stone_bricks"}, f"{NS}:stone_tile", 4),
    ("ash_bricks", ["AA", "AA"], {"A": f"{NS}:ash"}, f"{NS}:ash_bricks", 2),
    ("lapis_bricks", ["LL", "LL"], {"L": "minecraft:lapis_block"}, f"{NS}:lapis_bricks", 4),
    ("blackstone_tile", ["BB", "BB"], {"B": "minecraft:polished_blackstone_bricks"}, f"{NS}:blackstone_tile", 4),
    ("checker_block", ["QB", "BQ"], {"Q": "minecraft:quartz_block", "B": "minecraft:coal_block"}, f"{NS}:checker_block", 4),
    ("fine_wood", ["SS", "SS"], {"S": "minecraft:oak_planks"}, f"{NS}:fine_wood", 4),
    ("gold_bars", ["GGG", "GGG"], {"G": "minecraft:gold_ingot"}, f"{NS}:gold_bars", 16),
    ("gold_door", ["GG", "GG", "GG"], {"G": "minecraft:gold_ingot"}, f"{NS}:gold_door", 3),
    ("gold_trapdoor", ["GG", "GG"], {"G": "minecraft:gold_ingot"}, f"{NS}:gold_trapdoor", 1),
    ("netherite_door", ["NN", "NN", "NN"], {"N": "minecraft:netherite_ingot"}, f"{NS}:netherite_door", 3),
    ("netherite_trapdoor", ["NN", "NN"], {"N": "minecraft:netherite_ingot"}, f"{NS}:netherite_trapdoor", 1),
    ("iron_gate", ["IBI", "IBI"], {"I": "minecraft:iron_bars", "B": "minecraft:iron_ingot"}, f"{NS}:iron_gate", 1),
    ("gold_gate", ["GBG", "GBG"], {"G": f"{NS}:gold_bars", "B": "minecraft:gold_ingot"}, f"{NS}:gold_gate", 1),
    ("planter", ["B B", "BDB", "BBB"], {"B": "minecraft:brick", "D": "minecraft:dirt"}, f"{NS}:planter", 1),
    ("flower_box", ["P P", "PDP", "PPP"], {"P": "minecraft:oak_planks", "D": "minecraft:dirt"}, f"{NS}:flower_box", 1),
    ("blackboard", ["SSS", "SCS", "SSS"], {"S": "minecraft:stick", "C": "minecraft:black_wool"}, f"{NS}:blackboard", 1),
    ("doormat", ["WWW"], {"W": "minecraft:wheat"}, f"{NS}:doormat", 2),
    ("pancake", [" S ", "MEM", "WWW"], {"S": "minecraft:sugar", "M": "minecraft:milk_bucket", "E": "minecraft:egg", "W": "minecraft:wheat"}, f"{NS}:pancake", 4),
    ("sack", ["SFS", "F F", "FFF"], {"S": "minecraft:string", "F": f"{NS}:flax"}, f"{NS}:sack", 1),
    ("present", ["PPP", "PCP", "PPP"], {"P": "minecraft:paper", "C": "minecraft:chest"}, f"{NS}:present", 1),
    ("wrench", [" C ", " CC", "C  "], {"C": "minecraft:copper_ingot"}, f"{NS}:wrench", 1),
    ("key", ["GG", " G"], {"G": "minecraft:gold_nugget"}, f"{NS}:key", 1),
    ("bomb", [" S ", "IGI", " I "], {"S": "minecraft:string", "I": "minecraft:iron_ingot", "G": "minecraft:gunpowder"}, f"{NS}:bomb", 1),
    ("bomb_blue", [" S ", "DGD", " D "], {"S": "minecraft:string", "D": "minecraft:diamond_block", "G": f"{NS}:bomb"}, f"{NS}:bomb_blue", 1),
    ("flute", ["  B", " B ", "B  "], {"B": "minecraft:bamboo"}, f"{NS}:flute", 1),
    ("bubble_blower", [" S ", " G ", "I  "], {"S": f"{NS}:soap", "G": "minecraft:gold_nugget", "I": "minecraft:stick"}, f"{NS}:bubble_blower", 1),
    ("confetti_popper", [" P ", "RGY", " P "], {"P": "minecraft:paper", "R": "minecraft:red_dye", "G": "minecraft:gunpowder", "Y": "minecraft:yellow_dye"}, f"{NS}:confetti_popper", 2),
    ("speedometer", [" I ", "IRI", " I "], {"I": "minecraft:iron_ingot", "R": "minecraft:redstone"}, f"{NS}:speedometer", 1),
    ("altimeter", [" G ", "GCG", " G "], {"G": "minecraft:gold_ingot", "C": "minecraft:compass"}, f"{NS}:altimeter", 1),
    ("quiver", ["LSL", "L L", " L "], {"L": "minecraft:leather", "S": "minecraft:string"}, f"{NS}:quiver", 1),
    ("slingshot", ["S S", "T T", " T "], {"S": "minecraft:string", "T": "minecraft:stick"}, f"{NS}:slingshot", 1),
]

SHAPELESS_RECIPES: list[tuple[str, list[str], str, int]] = [
    ("soap", ["minecraft:water_bucket", "minecraft:porkchop", f"{NS}:ash"], f"{NS}:soap", 4),
    ("rope_arrow", ["minecraft:arrow", f"{NS}:rope"], f"{NS}:rope_arrow", 1),
    ("candy", ["minecraft:sugar", "minecraft:honey_bottle"], f"{NS}:candy", 2),
    ("antique_ink", ["minecraft:ink_sac", "minecraft:paper"], f"{NS}:antique_ink", 1),
    ("flint_shard", ["minecraft:flint"], f"{NS}:flint_shard", 4),
    ("flax_from_block", [f"{NS}:flax_block"], f"{NS}:flax", 9),
    ("flax_seeds", [f"{NS}:flax"], f"{NS}:flax_seeds", 1),
    ("globe_sepia", [f"{NS}:globe", f"{NS}:antique_ink"], f"{NS}:globe_sepia", 1),
    ("sugar_from_cube", [f"{NS}:sugar_cube"], "minecraft:sugar", 9),
    ("soap_from_block", [f"{NS}:soap_block"], f"{NS}:soap", 9),
]

# Curated clean-room palettes & categories for Supplementaries blocks/items.
BLOCK_ART: dict[str, tuple[tuple[int, int, int], str]] = {
    "hourglass": ((214, 174, 72), "glass"),
    "clock_block": ((166, 126, 78), "machine"),
    "speaker_block": ((142, 104, 62), "machine"),
    "bellows": ((156, 108, 66), "planks"),
    "spring_launcher": ((142, 148, 154), "machine"),
    "turn_table": ((132, 128, 122), "machine"),
    "pulley_block": ((158, 122, 74), "planks"),
    "rope": ((176, 146, 92), "wool"),
    "lock_block": ((152, 158, 166), "metal_block"),
    "safe": ((68, 72, 82), "metal_block"),
    "crank": ((152, 118, 78), "planks"),
    "relayer": ((146, 98, 92), "machine"),
    "cog_block": ((194, 116, 76), "metal_block"),
    "redstone_illuminator": ((222, 126, 62), "machine"),
    "wind_vane": ((104, 112, 124), "metal_block"),
    "enderman_head": ((32, 24, 42), "stone"),
    "bamboo_spikes": ((168, 182, 78), "planks"),
    "sconce": ((228, 168, 68), "metal_block"),
    "sconce_soul": ((92, 204, 214), "metal_block"),
    "sconce_glow": ((238, 224, 118), "metal_block"),
    "sconce_green": ((92, 214, 112), "metal_block"),
    "sconce_ender": ((178, 92, 224), "metal_block"),
    "sconce_lever": ((214, 156, 62), "metal_block"),
    "jar": ((174, 214, 224), "glass"),
    "cage": ((136, 142, 148), "metal_block"),
    "globe": ((74, 146, 198), "stone"),
    "globe_sepia": ((186, 154, 108), "stone"),
    "pedestal": ((158, 154, 148), "bricks"),
    "notice_board": ((168, 132, 86), "planks"),
    "item_shelf": ((162, 122, 76), "planks"),
    "urn": ((156, 96, 68), "bricks"),
    "ash": ((138, 136, 134), "stone"),
    "soap_block": ((238, 212, 228), "wool"),
    "sugar_cube": ((242, 238, 228), "stone"),
    "feather_block": ((238, 236, 228), "wool"),
    "bubble_block": ((154, 222, 244), "glass"),
    "flax_block": ((188, 168, 86), "wool"),
    "fodder": ((196, 174, 96), "wool"),
    "daub": ((214, 196, 156), "stone"),
    "timber_frame": ((158, 120, 74), "planks"),
    "stone_tile": ((142, 144, 146), "bricks"),
    "ash_bricks": ((124, 120, 118), "bricks"),
    "lapis_bricks": ((58, 86, 184), "bricks"),
    "blackstone_tile": ((54, 48, 56), "bricks"),
    "checker_block": ((218, 218, 218), "bricks"),
    "fine_wood": ((146, 102, 58), "planks"),
    "gold_bars": ((228, 192, 62), "metal_block"),
    "gold_door": ((228, 188, 58), "metal_block"),
    "gold_trapdoor": ((222, 182, 54), "metal_block"),
    "netherite_door": ((76, 64, 72), "metal_block"),
    "netherite_trapdoor": ((72, 60, 68), "metal_block"),
    "iron_gate": ((186, 192, 198), "metal_block"),
    "gold_gate": ((228, 192, 62), "metal_block"),
    "planter": ((166, 98, 68), "bricks"),
    "flower_box": ((158, 112, 68), "planks"),
    "blackboard": ((46, 52, 56), "stone"),
    "doormat": ((178, 142, 88), "wool"),
    "pancake": ((218, 168, 84), "wool"),
    "sack": ((168, 138, 92), "wool"),
    "present": ((196, 58, 58), "wool"),
}

ITEM_ART: dict[str, tuple[tuple[int, int, int], str]] = {
    "wrench": ((198, 118, 72), "pickaxe"),
    "soap": ((242, 206, 224), "ingot"),
    "key": ((234, 198, 68), "rod"),
    "bomb": ((58, 62, 68), "orb"),
    "bomb_blue": ((58, 128, 218), "orb"),
    "flute": ((188, 182, 92), "rod"),
    "bubble_blower": ((162, 222, 242), "rod"),
    "confetti_popper": ((224, 92, 148), "rod"),
    "speedometer": ((198, 78, 62), "orb"),
    "altimeter": ((218, 182, 68), "orb"),
    "rope_arrow": ((178, 148, 92), "rod"),
    "quiver": ((142, 92, 52), "chest"),
    "slingshot": ((148, 104, 58), "hoe"),
    "candy": ((238, 128, 168), "food"),
    "flax": ((148, 184, 78), "sapling"),
    "flax_seeds": ((132, 152, 68), "dust"),
    "flint_shard": ((84, 86, 92), "gem"),
    "antique_ink": ((118, 86, 52), "bottle"),
}


def make_supp_block_texture(bid: str) -> Image.Image:
    """Synthesize a crisp bespoke clean-room 16x16 RGBA texture for a Supplementaries block."""
    col, cat = BLOCK_ART.get(bid, ((152, 152, 152), "stone"))
    img = ca.make_texture(NS, bid, is_block=True, category=cat, color=col)
    px = img.load()
    if bid == "checker_block":
        for y in range(16):
            for x in range(16):
                light = ((x // 4) + (y // 4)) % 2 == 0
                base = (228, 226, 218) if light else (48, 48, 54)
                n = (ca._noise(ca._hash_bytes(f"chk:{bid}"), x, y) - 0.5) * 0.08
                px[x, y] = ca._tint(base, 1.0 + n)
    elif bid == "enderman_head":
        for y in range(16):
            for x in range(16):
                px[x, y] = ca._tint((28, 22, 34), 0.9 + ca._noise(b"em", x, y) * 0.2)
        for x in (3, 4, 5, 10, 11, 12):
            px[x, 7] = (206, 122, 242, 255)
            px[x, 8] = (232, 178, 252, 255)
        for x in (4, 11):
            px[x, 7] = (252, 222, 255, 255)
    elif bid == "globe" or bid == "globe_sepia":
        water = (62, 134, 198) if bid == "globe" else (196, 168, 122)
        land = (86, 162, 74) if bid == "globe" else (142, 108, 66)
        seed = ca._hash_bytes(f"globe:{bid}")
        for y in range(16):
            for x in range(16):
                c = land if ca._noise(seed, x // 2, y // 2) > 0.54 else water
                px[x, y] = ca._tint(c, 0.9 + (ca._noise(seed, x, y) - 0.5) * 0.16)
    elif bid == "present":
        ribbon = (238, 206, 72, 255)
        for i in range(16):
            for o in (7, 8):
                px[i, o] = ribbon
                px[o, i] = ribbon
    elif bid == "rope":
        for y in range(16):
            for x in range(16):
                twist = ((x + y * 2) // 2) % 3
                mul = 0.72 + twist * 0.18 + (ca._noise(b"rope", x, y) - 0.5) * 0.12
                px[x, y] = ca._tint(col, mul)
    elif bid == "blackboard":
        frame = (138, 98, 56, 255)
        for i in range(16):
            px[i, 0] = px[i, 15] = px[0, i] = px[15, i] = frame
        for x in range(3, 12):
            if x != 7:
                px[x, 5] = (224, 226, 228, 255)
        for x in range(3, 10):
            px[x, 8] = (206, 212, 218, 255)
    elif bid == "clock_block":
        d = ImageDraw.Draw(img)
        d.ellipse([3, 3, 12, 12], fill=(238, 232, 214, 255), outline=(92, 68, 38, 255))
        d.line([7, 7, 7, 4], fill=(42, 42, 48, 255))
        d.line([7, 7, 10, 7], fill=(178, 48, 48, 255))
    elif bid == "bubble_block":
        img = Image.new("RGBA", (16, 16), (146, 218, 244, 96))
        px = img.load()
        rim = (196, 238, 252, 215)
        for i in range(16):
            px[i, 0] = px[i, 15] = px[0, i] = px[15, i] = rim
        for x, y in ((3, 3), (4, 3), (3, 4), (5, 2), (12, 12), (11, 13)):
            px[x, y] = (242, 252, 255, 230)
    elif bid in ("gold_bars", "cage"):
        img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
        px = img.load()
        for i in range(16):
            for bar in (0, 5, 10, 15):
                px[bar, i] = ca._tint(col, 0.92 if bar % 2 == 0 else 1.1)
                if i in (0, 7, 15):
                    px[i, bar] = ca._tint(col, 0.85)
    elif bid == "pancake":
        for y in range(16):
            for x in range(16):
                rim = x in (0, 15) or y in (0, 15)
                px[x, y] = ca._tint((188, 128, 52) if rim else (228, 178, 92), 0.92 + ca._noise(b"pan", x, y) * 0.16)
        for x in range(6, 10):
            for y in range(6, 10):
                px[x, y] = (244, 224, 98, 255)
    return img


def make_supp_item_texture(iid: str) -> Image.Image:
    col, cat = ITEM_ART.get(iid, ((178, 168, 152), "gem"))
    return ca.make_texture(NS, iid, is_block=False, category=cat, color=col)


def box_el(frm: list[float], to: list[float], tex_ref: str = "#all") -> dict[str, object]:
    return {
        "from": frm,
        "to": to,
        "faces": {f: {"texture": tex_ref} for f in ("down", "up", "north", "south", "west", "east")},
    }


def write_special_block_models(assets_models: Path) -> None:
    """Emit all clean-room local block models (rope, crank, jar, cage, blackboard, flower_box, etc.)."""
    mb = assets_models / "block"
    # Rope parts (eliminates all upstream rope/rope_up jar-model warnings)
    rope_tex = {"all": f"{NS}:block/rope", "particle": f"{NS}:block/rope"}
    write_json(mb / "rope_knot.json", {"textures": rope_tex, "elements": [box_el([5, 5, 5], [11, 11, 11])]})
    write_json(mb / "rope_connection.json", {"textures": rope_tex, "elements": [box_el([7, 7, 0], [9, 9, 8])]})
    write_json(mb / "rope_up.json", {"textures": rope_tex, "elements": [box_el([7, 8, 7], [9, 16, 9])]})
    write_json(mb / "rope_down.json", {"textures": rope_tex, "elements": [box_el([7, 0, 7], [9, 8, 9])]})
    write_json(mb / "rope.json", {"textures": rope_tex, "elements": [box_el([7, 0, 7], [9, 16, 9])]})

    # Crank parts (base + 16 power handle positions)
    crank_tex = {"all": f"{NS}:block/crank", "particle": f"{NS}:block/crank"}
    write_json(
        mb / "crank" / "crank_base.json",
        {
            "textures": crank_tex,
            "elements": [
                box_el([4, 4, 14], [12, 12, 16]),
                box_el([6, 6, 11], [10, 10, 14]),
            ],
        },
    )
    for power in range(16):
        ang = (power / 16.0) * math.tau
        ox = 8.0 + math.cos(ang) * 4.5
        oy = 8.0 + math.sin(ang) * 4.5
        x0, x1 = sorted((round(min(8.0, ox) - 1.0, 2), round(max(8.0, ox) + 1.0, 2)))
        y0, y1 = sorted((round(min(8.0, oy) - 1.0, 2), round(max(8.0, oy) + 1.0, 2)))
        write_json(
            mb / "crank" / f"crank_handle_{power}.json",
            {
                "textures": crank_tex,
                "elements": [
                    box_el([x0, y0, 9], [x1, y1, 11]),
                    box_el([round(ox - 1.0, 2), round(oy - 1.0, 2), 6], [round(ox + 1.0, 2), round(oy + 1.0, 2), 9]),
                ],
            },
        )
    write_json(
        mb / "crank.json",
        {
            "textures": crank_tex,
            "elements": [
                box_el([4, 4, 14], [12, 12, 16]),
                box_el([6, 6, 11], [10, 10, 14]),
                box_el([7, 7, 6], [9, 13, 11]),
            ],
        },
    )

    # Bespoke silhouettes for iconic Supplementaries decor blocks
    write_json(
        mb / "jar.json",
        {
            "textures": {"all": f"{NS}:block/jar", "particle": f"{NS}:block/jar"},
            "elements": [
                box_el([3, 0, 3], [13, 12, 13]),
                box_el([4, 12, 4], [12, 14, 12]),
                box_el([5, 14, 5], [11, 16, 11]),
            ],
        },
    )
    write_json(
        mb / "cage.json",
        {
            "parent": "minecraft:block/cube_all",
            "textures": {"all": f"{NS}:block/cage"},
        },
    )
    write_json(
        mb / "pedestal.json",
        {
            "textures": {"all": f"{NS}:block/pedestal", "particle": f"{NS}:block/pedestal"},
            "elements": [
                box_el([2, 0, 2], [14, 3, 14]),
                box_el([4, 3, 4], [12, 13, 12]),
                box_el([2, 13, 2], [14, 16, 14]),
            ],
        },
    )
    write_json(
        mb / "blackboard.json",
        {
            "textures": {"all": f"{NS}:block/blackboard", "particle": f"{NS}:block/blackboard"},
            "elements": [box_el([0, 0, 14], [16, 16, 16])],
        },
    )
    write_json(
        mb / "flower_box.json",
        {
            "textures": {"all": f"{NS}:block/flower_box", "particle": f"{NS}:block/flower_box"},
            "elements": [box_el([1, 2, 10], [15, 8, 16])],
        },
    )
    write_json(
        mb / "flower_box_floor.json",
        {
            "textures": {"all": f"{NS}:block/flower_box", "particle": f"{NS}:block/flower_box"},
            "elements": [box_el([1, 0, 4], [15, 6, 12])],
        },
    )
    write_json(
        mb / "flower_box_ceiling.json",
        {
            "textures": {"all": f"{NS}:block/flower_box", "particle": f"{NS}:block/flower_box"},
            "elements": [box_el([1, 10, 4], [15, 16, 12])],
        },
    )
    write_json(
        mb / "item_shelf.json",
        {
            "textures": {"all": f"{NS}:block/item_shelf", "particle": f"{NS}:block/item_shelf"},
            "elements": [box_el([0, 6, 10], [16, 8, 16])],
        },
    )
    write_json(
        mb / "doormat.json",
        {
            "textures": {"all": f"{NS}:block/doormat", "particle": f"{NS}:block/doormat"},
            "elements": [box_el([1, 0, 3], [15, 1, 13])],
        },
    )
    write_json(
        mb / "hourglass.json",
        {
            "textures": {"all": f"{NS}:block/hourglass", "particle": f"{NS}:block/hourglass"},
            "elements": [
                box_el([4, 0, 4], [12, 2, 12]),
                box_el([5, 2, 5], [11, 14, 11]),
                box_el([4, 14, 4], [12, 16, 12]),
            ],
        },
    )
    write_json(
        mb / "enderman_head.json",
        {
            "textures": {"all": f"{NS}:block/enderman_head", "particle": f"{NS}:block/enderman_head"},
            "elements": [box_el([4, 0, 4], [12, 8, 12])],
        },
    )
    for g in ("globe", "globe_sepia"):
        write_json(
            mb / f"{g}.json",
            {
                "textures": {"all": f"{NS}:block/{g}", "particle": f"{NS}:block/{g}"},
                "elements": [
                    box_el([4, 0, 4], [12, 2, 12]),
                    box_el([7, 2, 7], [9, 5, 9]),
                    box_el([4, 5, 4], [12, 13, 12]),
                ],
            },
        )
    write_json(
        mb / "urn.json",
        {
            "textures": {"all": f"{NS}:block/urn", "particle": f"{NS}:block/urn"},
            "elements": [
                box_el([4, 0, 4], [12, 10, 12]),
                box_el([5, 10, 5], [11, 14, 11]),
            ],
        },
    )
    write_json(
        mb / "sack.json",
        {
            "textures": {"all": f"{NS}:block/sack", "particle": f"{NS}:block/sack"},
            "elements": [
                box_el([3, 0, 3], [13, 12, 13]),
                box_el([5, 12, 5], [11, 15, 11]),
            ],
        },
    )
    write_json(
        mb / "bamboo_spikes.json",
        {
            "textures": {"all": f"{NS}:block/bamboo_spikes", "particle": f"{NS}:block/bamboo_spikes"},
            "elements": [
                box_el([0, 0, 0], [16, 4, 16]),
                box_el([2, 4, 2], [5, 14, 5]),
                box_el([11, 4, 2], [14, 14, 5]),
                box_el([2, 4, 11], [5, 14, 14]),
                box_el([11, 4, 11], [14, 14, 14]),
            ],
        },
    )
    write_json(
        mb / "wind_vane.json",
        {
            "textures": {"all": f"{NS}:block/wind_vane", "particle": f"{NS}:block/wind_vane"},
            "elements": [
                box_el([7, 0, 7], [9, 14, 9]),
                box_el([7, 10, 2], [9, 13, 14]),
            ],
        },
    )
    for sc in ("sconce", "sconce_soul", "sconce_glow", "sconce_green", "sconce_ender", "sconce_lever"):
        write_json(
            mb / f"{sc}.json",
            {
                "textures": {"all": f"{NS}:block/{sc}", "particle": f"{NS}:block/{sc}"},
                "elements": [
                    box_el([6, 2, 12], [10, 10, 16]),
                    box_el([6, 10, 11], [10, 13, 15]),
                ],
            },
        )
    for layer_blk in ("ash", "fodder", "pancake"):
        for n in range(1, 9):
            write_json(
                mb / f"{layer_blk}_{n}.json",
                {
                    "textures": {"all": f"{NS}:block/{layer_blk}", "particle": f"{NS}:block/{layer_blk}"},
                    "elements": [box_el([2 if layer_blk == "pancake" else 0, 0, 2 if layer_blk == "pancake" else 0], [14 if layer_blk == "pancake" else 16, n * 2, 14 if layer_blk == "pancake" else 16])],
                },
            )
    for door in ("gold_door", "netherite_door"):
        write_json(
            mb / f"{door}.json",
            {
                "textures": {"all": f"{NS}:block/{door}", "particle": f"{NS}:block/{door}"},
                "elements": [box_el([0, 0, 0], [16, 16, 3])],
            },
        )
    for td in ("gold_trapdoor", "netherite_trapdoor"):
        write_json(
            mb / f"{td}.json",
            {
                "textures": {"all": f"{NS}:block/{td}", "particle": f"{NS}:block/{td}"},
                "elements": [box_el([0, 0, 0], [16, 3, 16])],
            },
        )
    for gate in ("iron_gate", "gold_gate"):
        write_json(
            mb / f"{gate}.json",
            {
                "textures": {"all": f"{NS}:block/{gate}", "particle": f"{NS}:block/{gate}"},
                "elements": [box_el([0, 4, 7], [16, 15, 9])],
            },
        )
    write_json(
        mb / "gold_bars.json",
        {
            "textures": {"all": f"{NS}:block/gold_bars", "particle": f"{NS}:block/gold_bars"},
            "elements": [box_el([7, 0, 0], [9, 16, 16])],
        },
    )


def build_generic_blockstate(bid: str) -> dict[str, object]:
    """Emit a valid clean-room blockstate matching `bid`'s declared state_properties."""
    if bid == "crank":
        return build_crank_blockstate()
    if bid == "rope":
        return build_rope_blockstate()
    if bid in ("ash", "fodder"):
        return {"variants": {f"layers={n}": {"model": f"{NS}:block/{bid}_{n}"} for n in range(1, 9)}}
    if bid == "pancake":
        variants: dict[str, dict[str, object]] = {}
        for n in range(1, 9):
            for t in TOPPING_5:
                variants[f"pancakes={n},topping={t}"] = {"model": f"{NS}:block/pancake_{n}"}
        return {"variants": variants}
    if bid == "flower_box":
        rot = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}}
        variants = {}
        for f, r in rot.items():
            variants[f"face=wall,facing={f}"] = {"model": f"{NS}:block/flower_box", **r}
            variants[f"face=floor,facing={f}"] = {"model": f"{NS}:block/flower_box_floor", **r}
            variants[f"face=ceiling,facing={f}"] = {"model": f"{NS}:block/flower_box_ceiling", **r}
        return {"variants": variants}
    if bid in BLOCK_STATE_DEFS:
        state_props, _ = BLOCK_STATE_DEFS[bid]
        if "facing" in state_props:
            vals = state_props["facing"]["values"]
            parts = []
            for f in vals:
                rot = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}, "up": {}, "down": {"x": 180}}.get(f, {})
                parts.append({"when": {"facing": f}, "apply": {"model": f"{NS}:block/{bid}", **rot}})
            return {"multipart": parts}
        if "axis" in state_props:
            return {
                "variants": {
                    "axis=x": {"model": f"{NS}:block/{bid}", "x": 90, "y": 90},
                    "axis=y": {"model": f"{NS}:block/{bid}"},
                    "axis=z": {"model": f"{NS}:block/{bid}", "x": 90},
                }
            }
    return {"variants": {"": {"model": f"{NS}:block/{bid}"}}}


def build_crank_blockstate() -> dict[str, object]:
    """Clean-room multipart blockstate with JSON string `when` values (fixes upstream integer keys)."""
    rotations: list[tuple[str, dict[str, int]]] = [
        ("north", {}),
        ("east", {"y": 90}),
        ("south", {"y": 180}),
        ("west", {"y": 270}),
        ("up", {"x": 270}),
        ("down", {"x": 90}),
    ]
    parts: list[dict[str, object]] = []
    for facing, rot in rotations:
        parts.append({"when": {"facing": facing}, "apply": {"model": f"{NS}:block/crank/crank_base", **rot}})
    for facing, rot in rotations:
        for power in range(16):
            parts.append(
                {
                    "when": {"facing": facing, "power": str(power)},
                    "apply": {"model": f"{NS}:block/crank/crank_handle_{power}", **rot},
                }
            )
    return {"multipart": parts}


def build_rope_blockstate() -> dict[str, object]:
    """Clean-room multipart blockstate with JSON string `when` values (fixes upstream bool keys)."""
    return {
        "multipart": [
            {"when": {"knot": "true"}, "apply": {"model": f"{NS}:block/rope_knot"}},
            {"when": {"north": "true"}, "apply": {"model": f"{NS}:block/rope_connection"}},
            {"when": {"east": "true"}, "apply": {"model": f"{NS}:block/rope_connection", "y": 90}},
            {"when": {"south": "true"}, "apply": {"model": f"{NS}:block/rope_connection", "y": 180}},
            {"when": {"west": "true"}, "apply": {"model": f"{NS}:block/rope_connection", "y": 270}},
            {"when": {"up": "true"}, "apply": {"model": f"{NS}:block/rope_up"}},
            {"when": {"down": "true"}, "apply": {"model": f"{NS}:block/rope_down"}},
        ]
    }


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def clear_generated(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    data_ns = MOD_DIR / "data" / NS
    assets_ns = MOD_DIR / "assets" / NS
    assets_items = assets_ns / "items"
    assets_models = assets_ns / "models"
    assets_blockstates = assets_ns / "blockstates"

    # Regenerate clean-room directories only. Never copy upstream ARR textures/models/sounds/lang.
    clear_generated(data_ns)
    clear_generated(MOD_DIR / "assets")
    assets_items.mkdir(parents=True, exist_ok=True)

    # 1. Blocks (data/supplementaries/horizon/block/<id>.json) + self-drop loot + item model stub
    for bid, template, hardness, resistance, sounds, req_tool, occludes, light in BLOCKS:
        props: dict[str, object] = {
            "hardness": hardness,
            "explosion_resistance": resistance,
            "sounds": sounds,
            "requires_tool": req_tool,
            "occludes": occludes,
        }
        if light > 0:
            props["light"] = light
        if bid in DYNAMIC_LIGHT_BLOCKS:
            props["dynamic_light"] = True

        decl: dict[str, object] = {
            "template": template,
            "item": True,
            "properties": props,
        }
        if bid in BLOCK_STATE_LIGHT:
            decl["state_light"] = BLOCK_STATE_LIGHT[bid]
        if bid in BLOCK_STATE_DEFS:
            state_props, default_state = BLOCK_STATE_DEFS[bid]
            # Validate default_state keys stay strictly inside state_props.
            assert set(default_state).issubset(state_props), f"{bid}: default_state keys outside state_properties"
            for pk, pv in default_state.items():
                assert pv in state_props[pk]["values"], f"{bid}: invalid default {pk}={pv}"
            decl["state_properties"] = state_props
            decl["default_state"] = default_state
        if bid in BLOCK_STATE_LIGHT:
            sp_keys = set(BLOCK_STATE_DEFS.get(bid, ({}, {}))[0])
            assert set(BLOCK_STATE_LIGHT[bid]["properties"]).issubset(sp_keys), f"{bid}: state_light outside state_properties"

        write_json(data_ns / "horizon" / "block" / f"{bid}.json", decl)

        # Horizon 26.4.1 clean-room self-drop loot table
        if bid != "bubble_block":
            write_json(
                data_ns / "loot_table" / "blocks" / f"{bid}.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "rolls": 1,
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                        }
                    ],
                    "random_sequence": f"{NS}:blocks/{bid}",
                },
            )
        else:
            write_json(
                data_ns / "loot_table" / "blocks" / f"{bid}.json",
                {"type": "minecraft:block", "pools": [], "random_sequence": f"{NS}:blocks/{bid}"},
            )
        # 100% clean-room 16x16 block texture + default cube_all model (overridden below for special silhouettes)
        tex_img = make_supp_block_texture(bid)
        ca.save_png(tex_img, assets_ns / "textures" / "block" / f"{bid}.png")
        write_json(
            assets_models / "block" / f"{bid}.json",
            {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/{bid}"}},
        )
        item_parent = f"{NS}:block/{bid}_1" if bid in ("ash", "fodder", "pancake") else f"{NS}:block/{bid}"
        write_json(assets_models / "item" / f"{bid}.json", {"parent": item_parent})
        write_json(
            assets_items / f"{bid}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}},
        )

    # 2. Items (data/supplementaries/horizon/item/<id>.json) + clean-room item PNG + model
    for iid, template, max_stack in ITEMS:
        decl = {"template": template}
        if max_stack != 64:
            decl["max_stack_size"] = max_stack
        write_json(data_ns / "horizon" / "item" / f"{iid}.json", decl)
        tex_img = make_supp_item_texture(iid)
        ca.save_png(tex_img, assets_ns / "textures" / "item" / f"{iid}.png")
        write_json(
            assets_models / "item" / f"{iid}.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{iid}"}},
        )
        write_json(
            assets_items / f"{iid}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"}},
        )

    # 3. Clean-room special block models (rope/rope_up/crank/jar/cage/blackboard/flower_box/etc.) & all 60 blockstates
    write_special_block_models(assets_models)
    for bid, *_ in BLOCKS:
        write_json(assets_blockstates / f"{bid}.json", build_generic_blockstate(bid))

    # 3b. Clean-room en_us.json + blocks.json atlas
    lang: dict[str, str] = {
        "tab.supplementaries.supplementaries": "Supplementaries",
        f"itemGroup.{NS}": "Supplementaries",
        f"itemGroup.{NS}.{NS}": "Supplementaries",
    }
    atlas_sources: list[dict[str, str]] = []
    for bid, *_ in BLOCKS:
        lang[f"block.{NS}.{bid}"] = ca.title_case_id(bid)
        atlas_sources.append({"type": "minecraft:single", "resource": f"{NS}:block/{bid}"})
    for iid, *_ in ITEMS:
        lang[f"item.{NS}.{iid}"] = ca.title_case_id(iid)
        atlas_sources.append({"type": "minecraft:single", "resource": f"{NS}:item/{iid}"})
    write_json(assets_ns / "lang" / "en_us.json", lang)
    write_json(MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json", {"sources": sorted(atlas_sources, key=lambda s: s["resource"])})

    # 4. Creative tab (uses real upstream lang key `tab.supplementaries.supplementaries`)
    all_tab_items = [f"{NS}:{b[0]}" for b in BLOCKS] + [f"{NS}:{i[0]}" for i in ITEMS]
    write_json(
        data_ns / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": "tab.supplementaries.supplementaries",
            "icon": f"{NS}:globe",
            "items": all_tab_items,
        },
    )

    # 5. Clean-room recipes
    for rname, pattern, keys, result, count in SHAPED_RECIPES:
        write_json(
            data_ns / "recipe" / f"{rname}.json",
            {
                "type": "minecraft:crafting_shaped",
                "pattern": pattern,
                "key": keys,
                "result": {"id": result, "count": count},
            },
        )
    for rname, ingredients, result, count in SHAPELESS_RECIPES:
        write_json(
            data_ns / "recipe" / f"{rname}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "ingredients": ingredients,
                "result": {"id": result, "count": count},
            },
        )

    # 6. Clean-room tags (kept strictly inside supplementaries namespace)
    write_json(
        data_ns / "tags" / "block" / "sconces.json",
        {"replace": False, "values": [f"{NS}:{b[0]}" for b in BLOCKS if b[0].startswith("sconce")]},
    )
    write_json(
        data_ns / "tags" / "block" / "lockable.json",
        {"replace": False, "values": [f"{NS}:lock_block", f"{NS}:safe"]},
    )
    write_json(
        data_ns / "tags" / "block" / "redstone_blocks.json",
        {
            "replace": False,
            "values": [
                f"{NS}:bellows",
                f"{NS}:spring_launcher",
                f"{NS}:turn_table",
                f"{NS}:speaker_block",
                f"{NS}:crank",
                f"{NS}:relayer",
                f"{NS}:cog_block",
                f"{NS}:redstone_illuminator",
                f"{NS}:enderman_head",
            ],
        },
    )
    write_json(
        data_ns / "tags" / "item" / "bombs.json",
        {"replace": False, "values": [f"{NS}:bomb", f"{NS}:bomb_blue"]},
    )

    print(
        f"[supplementaries CLEAN_ROOM_ORIGINAL] blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"block_pngs={len(BLOCKS)} item_pngs={len(ITEMS)} "
        f"recipes={len(SHAPED_RECIPES) + len(SHAPELESS_RECIPES)} loot={len(BLOCKS) - 1} "
        f"blockstates={len(BLOCKS)} item_defs={len(BLOCKS) + len(ITEMS)} lang_keys={len(lang)}"
    )


if __name__ == "__main__":
    main()
