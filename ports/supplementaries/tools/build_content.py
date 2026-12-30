#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registry declarations, recipes, loot tables,
tags, and clean-room asset overrides for Supplementaries (`supplementaries`).

Asset policy: ARR_USE_JAR
- Upstream textures, models, sounds, and lang files are NEVER copied into mod/assets/ or .hmod.
- Client-side visual assets stay in the player's local jar wired via `[[jar]]` in horizon-mod.toml
  (`take = ["assets/supplementaries", "assets/minecraft/atlases"]`).
- `assets/supplementaries/items/<id>.json` are minimal clean-room Horizon 26.4.1 item model
  definition stubs pointing at `supplementaries:item/<id>`.
- Minimal clean-room JSON overrides under `assets/supplementaries/models/` and `blockstates/`
  replace upstream custom loaders, missing textures, `builtin/entity` placeholders, and
  non-string multipart `"when"` values using only parent refs or vanilla textures.
- Every `"sounds"` field in `horizon/block/*.json` uses a real vanilla block ID.
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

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

# Clean-room JSON model overrides replacing custom loaders, missing textures, and builtin/entity.
MODEL_OVERRIDES: dict[str, dict[str, object]] = {
    # 6 block custom loader overrides
    "block/blackboard": {"parent": f"{NS}:special_models/block/blackboard_frame"},
    "block/flower_box": {"parent": f"{NS}:block/flower_box_model"},
    "block/flower_box_ceiling": {"parent": f"{NS}:block/flower_box_ceiling_model"},
    "block/flower_box_floor": {"parent": f"{NS}:block/flower_box_floor_model"},
    "block/jar": {"parent": f"{NS}:block/jar_model"},
    "block/timber_frame_loader": {"parent": f"{NS}:block/timber_frame"},
    # 3 item custom loader overrides (neoforge:separate_transforms)
    "item/confetti_popper": {"parent": f"{NS}:special_models/item/confetti_popper_in_hand"},
    "item/flute": {"parent": f"{NS}:special_models/item/flute_gui"},
    "item/quiver": {"parent": f"{NS}:item/quiver_gui"},
    # 2 missing texture item overrides (no PNGs present in upstream 1.21.1-4.0.2 jar)
    "item/flint_shard": {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/flint"}},
    "item/speedometer": {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/clock_00"}},
    # 5 builtin/entity item/block visibility overrides
    "item/jar": {"parent": f"{NS}:block/jar_model"},
    "item/cage": {"parent": f"{NS}:block/cage"},
    "item/blackboard": {"parent": f"{NS}:special_models/block/blackboard_frame"},
    "item/altimeter": {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/altimeter/altimeter"}},
    "item/bubble_block": {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/bubble_block"}},
    "block/bubble_block": {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/bubble_block"}},
}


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
        # Minimal clean-room Horizon 26.4.1 item model wiring stub referencing [[jar]] / override layer
        write_json(
            assets_items / f"{bid}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}},
        )

    # 2. Items (data/supplementaries/horizon/item/<id>.json) + item model stub
    for iid, template, max_stack in ITEMS:
        decl = {"template": template}
        if max_stack != 64:
            decl["max_stack_size"] = max_stack
        write_json(data_ns / "horizon" / "item" / f"{iid}.json", decl)
        write_json(
            assets_items / f"{iid}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"}},
        )

    # 3. Clean-room model & blockstate overrides (eliminating custom loaders, missing textures, non-string when)
    for rel_model, body in MODEL_OVERRIDES.items():
        write_json(assets_models / f"{rel_model}.json", body)
    write_json(assets_blockstates / "crank.json", build_crank_blockstate())
    write_json(assets_blockstates / "rope.json", build_rope_blockstate())
    write_json(
        assets_blockstates / "bubble_block.json",
        {"variants": {"": {"model": f"{NS}:block/bubble_block"}}},
    )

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
        f"[ARR_USE_JAR clean-room] blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"recipes={len(SHAPED_RECIPES) + len(SHAPELESS_RECIPES)} loot={len(BLOCKS) - 1} "
        f"item_stubs={len(BLOCKS) + len(ITEMS)} model_overrides={len(MODEL_OVERRIDES)} blockstate_overrides=3"
    )


if __name__ == "__main__":
    main()
