#!/usr/bin/env python3
"""Standalone clean-room Horizon 26.4.1 content & pixel-art builder for Railcraft Reborn.

Asset policy: CLEAN_ROOM_ORIGINAL
- Zero [[jar]] dependencies; NEVER opens, reads, traces, or copies any upstream jar.
- Synthesizes 100% original cohesive 16x16 railway/industrial pixel art (dark iron, creosote
  sleeper wood, signal red/amber/green, boiler brass, kiln brick) via scaffold/cleanroom_art.py.
- Smartly reuses track textures across 30 rail blocks and base housings across boilers, tanks,
  signal boxes, and detectors for compact GPU atlas headroom.
- Preserves all 97 blocks, 71 standalone items (168 total items), 97 loot tables, 26 recipes,
  and 1 creative tab.
"""
from __future__ import annotations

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
ASSETS_DIR = MOD_DIR / "assets"
NS = "railcraft"

# Clean-room Horizon 26.4.1 block declarations:
# (id, template, hardness, explosion_resistance, sound_block_id, requires_tool, occludes)
BLOCKS: list[tuple[str, str, float, float, str, bool, bool]] = [
    # Tracks (30)
    ("strap_iron_track", "minecraft:rail", 0.5, 0.5, "minecraft:iron_block", False, False),
    ("abandoned_track", "minecraft:rail", 0.4, 0.4, "minecraft:iron_block", False, False),
    ("reinforced_track", "minecraft:rail", 2.0, 1200.0, "minecraft:iron_block", True, False),
    ("high_speed_track", "minecraft:rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("high_speed_electric_track", "minecraft:rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("electric_track", "minecraft:rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("iron_activator_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_booster_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("high_speed_booster_track", "minecraft:powered_rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("high_speed_transition_track", "minecraft:powered_rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("iron_launcher_track", "minecraft:powered_rail", 0.8, 0.8, "minecraft:iron_block", False, False),
    ("iron_one_way_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_locking_track", "minecraft:powered_rail", 0.8, 0.8, "minecraft:iron_block", False, False),
    ("iron_throttle_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_buffer_stop_track", "minecraft:rail", 1.2, 6.0, "minecraft:iron_block", False, False),
    ("iron_detector_track", "minecraft:detector_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_control_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_whistle_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_turnout_track", "minecraft:rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_wye_track", "minecraft:rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_junction_track", "minecraft:rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_coupler_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_disembarking_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_embarking_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_dumping_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_gated_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_locomotive_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_routing_track", "minecraft:detector_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("elevator_track", "minecraft:powered_rail", 0.8, 0.8, "minecraft:iron_block", False, False),
    ("force_track", "minecraft:powered_rail", 1.2, 6.0, "minecraft:iron_block", False, False),
    # Machines & multiblocks (16)
    ("coke_oven_bricks", "minecraft:bricks", 2.0, 6.0, "minecraft:stone", True, True),
    ("blast_furnace_bricks", "minecraft:bricks", 3.0, 10.0, "minecraft:stone", True, True),
    ("crusher", "minecraft:iron_block", 3.5, 10.0, "minecraft:iron_block", True, True),
    ("manual_rolling_machine", "minecraft:crafting_table", 2.5, 6.0, "minecraft:oak_planks", False, True),
    ("powered_rolling_machine", "minecraft:iron_block", 3.0, 8.0, "minecraft:iron_block", True, True),
    ("steam_oven", "minecraft:iron_block", 3.0, 8.0, "minecraft:iron_block", True, True),
    ("steam_turbine", "minecraft:iron_block", 3.5, 10.0, "minecraft:iron_block", True, True),
    ("water_tank_siding", "minecraft:oak_planks", 2.0, 4.0, "minecraft:oak_planks", False, True),
    ("low_pressure_steam_boiler_tank", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("high_pressure_steam_boiler_tank", "minecraft:iron_block", 4.0, 12.0, "minecraft:iron_block", True, False),
    ("solid_fueled_firebox", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("fluid_fueled_firebox", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("void_chest", "minecraft:obsidian", 5.0, 1200.0, "minecraft:stone", True, False),
    ("world_spike", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("personal_world_spike", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("chimney", "minecraft:bricks", 2.0, 6.0, "minecraft:stone", True, False),
    # Signals & detectors (18)
    ("block_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("distant_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("token_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_controller_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_receiver_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_capacitor_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_interlock_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_sequencer_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("train_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("item_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("tank_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("mob_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("player_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("empty_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("any_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("locomotive_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("switch_track_lever", "minecraft:iron_block", 1.5, 4.0, "minecraft:iron_block", False, False),
    ("switch_track_motor", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    # Ores & storage blocks (33)
    ("lead_ore", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_lead_ore", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("nickel_ore", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_nickel_ore", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("silver_ore", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_silver_ore", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("sulfur_ore", "minecraft:coal_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_sulfur_ore", "minecraft:deepslate_coal_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("tin_ore", "minecraft:copper_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_tin_ore", "minecraft:deepslate_copper_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("zinc_ore", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_zinc_ore", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("saltpeter_ore", "minecraft:sandstone", 1.5, 1.5, "minecraft:stone", True, True),
    ("firestone_ore", "minecraft:netherrack", 3.0, 6.0, "minecraft:stone", True, True),
    ("coal_coke_block", "minecraft:coal_block", 5.0, 6.0, "minecraft:stone", True, True),
    ("brass_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("bronze_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("invar_block", "minecraft:iron_block", 5.0, 8.0, "minecraft:iron_block", True, True),
    ("lead_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("nickel_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("silver_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("steel_block", "minecraft:iron_block", 5.0, 10.0, "minecraft:iron_block", True, True),
    ("tin_block", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True),
    ("zinc_block", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True),
    ("crushed_obsidian", "minecraft:obsidian", 10.0, 1200.0, "minecraft:stone", True, True),
    ("quarried_stone", "minecraft:stone", 1.5, 6.0, "minecraft:stone", True, True),
    ("abyssal_stone", "minecraft:deepslate", 2.0, 6.0, "minecraft:deepslate", True, True),
    ("white_iron_tank_wall", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("white_iron_tank_valve", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("white_iron_tank_gauge", "minecraft:glass", 3.0, 10.0, "minecraft:glass", True, False),
    ("white_steel_tank_wall", "minecraft:iron_block", 4.5, 16.0, "minecraft:iron_block", True, True),
    ("white_steel_tank_valve", "minecraft:iron_block", 4.5, 16.0, "minecraft:iron_block", True, True),
    ("white_steel_tank_gauge", "minecraft:glass", 4.5, 16.0, "minecraft:glass", True, False),
]

ITEMS: list[tuple[str, str]] = [
    ("iron_crowbar", "minecraft:iron_shovel"),
    ("steel_crowbar", "minecraft:iron_shovel"),
    ("diamond_crowbar", "minecraft:diamond_shovel"),
    ("seasons_crowbar", "minecraft:diamond_shovel"),
    ("signal_tuner", "minecraft:compass"),
    ("signal_block_surveyor", "minecraft:compass"),
    ("whistle_tuner", "minecraft:goat_horn"),
    ("charge_meter", "minecraft:clock"),
    ("coal_coke", "minecraft:coal"),
    ("slag", "minecraft:flint"),
    ("creosote_bucket", "minecraft:water_bucket"),
    ("raw_firestone", "minecraft:blaze_powder"),
    ("cut_firestone", "minecraft:blaze_powder"),
    ("refined_firestone", "minecraft:fire_charge"),
    ("cracked_firestone", "minecraft:blaze_powder"),
    ("steel_ingot", "minecraft:iron_ingot"),
    ("steel_nugget", "minecraft:iron_nugget"),
    ("steel_plate", "minecraft:iron_ingot"),
    ("steel_gear", "minecraft:iron_ingot"),
    ("bronze_ingot", "minecraft:copper_ingot"),
    ("bronze_nugget", "minecraft:iron_nugget"),
    ("bronze_plate", "minecraft:copper_ingot"),
    ("bronze_gear", "minecraft:copper_ingot"),
    ("brass_ingot", "minecraft:gold_ingot"),
    ("brass_nugget", "minecraft:gold_nugget"),
    ("brass_plate", "minecraft:gold_ingot"),
    ("brass_gear", "minecraft:gold_ingot"),
    ("invar_ingot", "minecraft:iron_ingot"),
    ("lead_ingot", "minecraft:iron_ingot"),
    ("nickel_ingot", "minecraft:iron_ingot"),
    ("silver_ingot", "minecraft:iron_ingot"),
    ("tin_ingot", "minecraft:iron_ingot"),
    ("zinc_ingot", "minecraft:iron_ingot"),
    ("standard_rail", "minecraft:stick"),
    ("advanced_rail", "minecraft:stick"),
    ("high_speed_rail", "minecraft:stick"),
    ("reinforced_rail", "minecraft:stick"),
    ("wooden_rail", "minecraft:stick"),
    ("electric_rail", "minecraft:stick"),
    ("wooden_tie", "minecraft:stick"),
    ("stone_tie", "minecraft:brick"),
    ("wooden_railbed", "minecraft:stick"),
    ("stone_railbed", "minecraft:brick"),
    ("rebar", "minecraft:iron_ingot"),
    ("sulfur_dust", "minecraft:glowstone_dust"),
    ("saltpeter_dust", "minecraft:sugar"),
    ("coal_dust", "minecraft:gunpowder"),
    ("charcoal_dust", "minecraft:gunpowder"),
    ("obsidian_dust", "minecraft:gunpowder"),
    ("turbine_blade", "minecraft:iron_ingot"),
    ("turbine_disk", "minecraft:iron_ingot"),
    ("turbine_rotor", "minecraft:iron_ingot"),
    ("iron_tunnel_bore_head", "minecraft:iron_pickaxe"),
    ("bronze_tunnel_bore_head", "minecraft:iron_pickaxe"),
    ("steel_tunnel_bore_head", "minecraft:iron_pickaxe"),
    ("diamond_tunnel_bore_head", "minecraft:diamond_pickaxe"),
    ("netherite_tunnel_bore_head", "minecraft:netherite_pickaxe"),
    ("ticket", "minecraft:paper"),
    ("golden_ticket", "minecraft:paper"),
    ("routing_table_book", "minecraft:writable_book"),
    ("steel_sword", "minecraft:iron_sword"),
    ("steel_pickaxe", "minecraft:iron_pickaxe"),
    ("steel_axe", "minecraft:iron_axe"),
    ("steel_shovel", "minecraft:iron_shovel"),
    ("steel_hoe", "minecraft:iron_hoe"),
    ("steel_helmet", "minecraft:iron_helmet"),
    ("steel_chestplate", "minecraft:iron_chestplate"),
    ("steel_leggings", "minecraft:iron_leggings"),
    ("steel_boots", "minecraft:iron_boots"),
    ("goggles", "minecraft:leather_helmet"),
    ("overalls", "minecraft:leather_leggings"),
]

ITEM_COMPONENTS: dict[str, dict[str, Any]] = {
    "coal_coke": {"minecraft:cooking_fuel": {"burn_time": 3200, "speed_multiplier": 1.0}},
    "creosote_bucket": {"minecraft:cooking_fuel": {"burn_time": 800, "speed_multiplier": 1.0}},
    "steel_sword": {"minecraft:max_damage": 500},
    "steel_pickaxe": {"minecraft:max_damage": 500},
    "steel_axe": {"minecraft:max_damage": 500},
    "steel_shovel": {"minecraft:max_damage": 500},
    "steel_hoe": {"minecraft:max_damage": 500},
}

ITEM_CRAFTING_REMAINDERS: dict[str, str] = {"creosote_bucket": "minecraft:bucket"}
BLOCK_COMPONENTS: dict[str, dict[str, Any]] = {
    "coal_coke_block": {"minecraft:cooking_fuel": {"burn_time": 32000, "speed_multiplier": 1.0}},
}

STORAGE_BLOCK_RECIPES: list[tuple[str, str]] = [
    ("coal_coke", "coal_coke_block"), ("steel_ingot", "steel_block"), ("bronze_ingot", "bronze_block"),
    ("brass_ingot", "brass_block"), ("invar_ingot", "invar_block"), ("lead_ingot", "lead_block"),
    ("nickel_ingot", "nickel_block"), ("silver_ingot", "silver_block"), ("tin_ingot", "tin_block"),
    ("zinc_ingot", "zinc_block"), ("steel_nugget", "steel_ingot"), ("bronze_nugget", "bronze_ingot"),
    ("brass_nugget", "brass_ingot"),
]

ORE_DUST_DROPS: dict[str, str] = {
    "sulfur_ore": "railcraft:sulfur_dust",
    "deepslate_sulfur_ore": "railcraft:sulfur_dust",
    "saltpeter_ore": "railcraft:saltpeter_dust",
}

ALL_RAIL_SHAPES = (
    "north_south", "east_west", "ascending_east", "ascending_west",
    "ascending_north", "ascending_south", "south_east", "south_west",
    "north_west", "north_east",
)

# Railcraft cohesive industrial palette
RC_COLORS: dict[str, tuple[int, int, int]] = {
    "iron": (82, 86, 94),
    "steel": (68, 72, 80),
    "creosote": (82, 54, 34),
    "brass": (208, 168, 68),
    "bronze": (176, 122, 66),
    "invar": (152, 160, 152),
    "lead": (86, 92, 112),
    "nickel": (188, 184, 146),
    "silver": (202, 212, 224),
    "tin": (176, 192, 196),
    "zinc": (172, 188, 174),
    "signal_red": (204, 44, 42),
    "signal_amber": (232, 172, 44),
    "signal_green": (58, 192, 76),
    "boiler_brass": (198, 154, 62),
    "coke_brick": (142, 74, 58),
    "blast_brick": (112, 58, 52),
    "sulfur": (224, 212, 72),
    "saltpeter": (228, 224, 212),
    "firestone": (234, 96, 36),
    "quarried": (198, 194, 184),
    "abyssal": (46, 48, 56),
    "white_tank": (214, 216, 218),
    "force": (98, 182, 242),
}


def _tex_track(rail_rgb: tuple[int, int, int], tie_rgb: tuple[int, int, int], accent_rgb: tuple[int, int, int] | None = None, lit: bool = False) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    # Creosote wooden sleepers
    for ty in (2, 6, 10, 14):
        for x in range(1, 15):
            px[x, ty] = ca._tint(tie_rgb, 0.92 + (0.08 if x % 2 == 0 else -0.06))
            px[x, ty + 1 if ty < 15 else 15] = ca._tint(tie_rgb, 0.64)
    # Parallel rails
    for y in range(16):
        for rx in (3, 12):
            px[rx - 1, y] = ca._tint(rail_rgb, 0.65)
            px[rx, y] = ca._tint(rail_rgb, 1.18)
            px[rx + 1, y] = ca._tint(rail_rgb, 0.55)
    # Optional center power/signal strip
    if accent_rgb is not None:
        mul = 1.28 if lit else 0.72
        for y in range(16):
            if lit or y % 2 == 0:
                px[7, y] = ca._tint(accent_rgb, mul)
                px[8, y] = ca._tint(accent_rgb, mul * 0.85)
    return img


def _tex_detector_front(seed: bytes, lamp_rgb: tuple[int, int, int]) -> Image.Image:
    img = ca._block_metal(seed, RC_COLORS["iron"])
    px = img.load()
    for y in range(5, 11):
        for x in range(5, 11):
            if y in (5, 10) or x in (5, 10):
                px[x, y] = (34, 36, 42, 255)
            elif 6 <= x <= 9 and 6 <= y <= 9:
                px[x, y] = ca._tint(lamp_rgb, 1.2 if (x in (6, 7) and y in (6, 7)) else 0.92)
    return img


def _tex_signal_face(seed: bytes, lamps: list[tuple[int, int, int]]) -> Image.Image:
    img = ca._block_metal(seed, (48, 50, 56))
    px = img.load()
    for i, col in enumerate(lamps):
        cy = 4 + i * 4
        for dy in (0, 1):
            for dx in (0, 1, 2, 3):
                px[6 + dx, cy + dy] = ca._tint(col, 1.22 if dx == 1 else 0.96)
    return img


def _tex_firebox(seed: bytes, fluid: bool) -> Image.Image:
    img = ca._block_metal(seed, RC_COLORS["iron"])
    px = img.load()
    for y in range(4, 13):
        for x in range(3, 13):
            if y in (4, 12) or x in (3, 12):
                px[x, y] = ca._tint(RC_COLORS["boiler_brass"], 0.92)
            elif fluid:
                px[x, y] = (232, 118, 34, 255) if y > 8 else (58, 42, 38, 255)
            else:
                px[x, y] = (36, 32, 32, 255) if x % 2 == 0 else (238, 122, 34, 255)
    return img


def _tex_boiler(seed: bytes, body: tuple[int, int, int], band: tuple[int, int, int]) -> Image.Image:
    img = ca._block_metal(seed, body)
    px = img.load()
    for y in (3, 4, 11, 12):
        for x in range(1, 15):
            px[x, y] = ca._tint(band, 1.08 if y in (3, 11) else 0.78)
    return img


def _tex_tank_valve(seed: bytes, body: tuple[int, int, int]) -> Image.Image:
    img = ca._block_metal(seed, body)
    px = img.load()
    for y in range(5, 11):
        for x in range(5, 11):
            if (x - 7.5) ** 2 + (y - 7.5) ** 2 <= 9:
                px[x, y] = ca._tint(RC_COLORS["signal_red"], 1.08)
    for x in range(6, 10):
        px[x, 7] = (38, 40, 44, 255)
    for y in range(6, 10):
        px[7, y] = (38, 40, 44, 255)
    return img


def generate_block_textures(tex_dir: Path) -> int:
    def save(rel: str, img: Image.Image) -> None:
        ca.save_png(img, tex_dir / f"{rel}.png")

    # 1. Shared track textures (14 PNGs covering all 30 rail blocks!)
    save("track_standard", _tex_track((154, 160, 168), RC_COLORS["creosote"]))
    save("track_abandoned", _tex_track((122, 92, 68), (68, 48, 34)))
    save("track_reinforced", _tex_track((86, 94, 108), (58, 56, 62)))
    save("track_high_speed", _tex_track(RC_COLORS["brass"], (72, 48, 32)))
    save("track_electric", _tex_track((162, 168, 174), RC_COLORS["creosote"], (196, 108, 62), False))
    save("track_booster_off", _tex_track((172, 152, 92), RC_COLORS["creosote"], RC_COLORS["signal_red"], False))
    save("track_booster_on", _tex_track((212, 178, 86), RC_COLORS["creosote"], RC_COLORS["signal_red"], True))
    save("track_activator_off", _tex_track((144, 150, 158), RC_COLORS["creosote"], (172, 62, 52), False))
    save("track_activator_on", _tex_track((144, 150, 158), RC_COLORS["creosote"], (242, 72, 58), True))
    save("track_detector_off", _tex_track((148, 154, 162), RC_COLORS["creosote"], (92, 168, 212), False))
    save("track_detector_on", _tex_track((148, 154, 162), RC_COLORS["creosote"], (92, 224, 242), True))
    save("track_force_off", _tex_track(RC_COLORS["force"], (52, 58, 72), RC_COLORS["force"], False))
    save("track_force_on", _tex_track(RC_COLORS["force"], (52, 58, 72), (178, 232, 252), True))
    save("track_switch", _tex_track((168, 172, 178), RC_COLORS["creosote"], RC_COLORS["signal_amber"], False))

    # 2. Machine, boiler, firebox, signal, detector housings (16 PNGs)
    save("coke_oven_bricks", ca._block_bricks(ca._hash_bytes("rc:cob"), RC_COLORS["coke_brick"]))
    save("blast_furnace_bricks", ca._block_bricks(ca._hash_bytes("rc:bfb"), RC_COLORS["blast_brick"]))
    save("crusher_side", ca._block_metal(ca._hash_bytes("rc:cs"), RC_COLORS["iron"]))
    save("crusher_top", _tex_detector_front(ca._hash_bytes("rc:ct"), RC_COLORS["brass"]))
    save("water_tank_siding", ca._block_planks(ca._hash_bytes("rc:wts"), (132, 92, 56)))
    save("boiler_lp", _tex_boiler(ca._hash_bytes("rc:blp"), (126, 132, 140), RC_COLORS["boiler_brass"]))
    save("boiler_hp", _tex_boiler(ca._hash_bytes("rc:bhp"), RC_COLORS["steel"], RC_COLORS["signal_red"]))
    save("firebox_solid", _tex_firebox(ca._hash_bytes("rc:fbs"), False))
    save("firebox_fluid", _tex_firebox(ca._hash_bytes("rc:fbf"), True))
    save("steam_machine", _tex_boiler(ca._hash_bytes("rc:stm"), RC_COLORS["iron"], RC_COLORS["boiler_brass"]))
    save("rolling_wood", ca._block_planks(ca._hash_bytes("rc:rw"), (128, 86, 48)))
    save("void_chest", ca._block_metal(ca._hash_bytes("rc:vc"), (44, 34, 62)))
    save("signal_housing", ca._block_metal(ca._hash_bytes("rc:sh"), (54, 56, 64)))
    save("signal_box_red", _tex_signal_face(ca._hash_bytes("rc:sbr"), [RC_COLORS["signal_red"], RC_COLORS["signal_amber"], RC_COLORS["signal_green"]]))
    save("signal_box_amber", _tex_signal_face(ca._hash_bytes("rc:sba"), [RC_COLORS["signal_amber"], RC_COLORS["signal_red"]]))
    save("signal_box_blue", _tex_signal_face(ca._hash_bytes("rc:sbb"), [(72, 152, 232), RC_COLORS["signal_green"]]))

    # 3. Detectors (8 color-coded fronts sharing crusher_side on other faces!)
    for name, col in (
        ("train", RC_COLORS["signal_red"]), ("item", RC_COLORS["brass"]),
        ("tank", (62, 146, 224)), ("mob", RC_COLORS["signal_green"]),
        ("player", (72, 212, 216)), ("empty", (152, 156, 162)),
        ("any", (228, 228, 232)), ("locomotive", (232, 122, 42)),
    ):
        save(f"det_{name}", _tex_detector_front(ca._hash_bytes(f"rc:det:{name}"), col))

    # 4. Ores (14)
    ore_defs = [
        ("lead", False), ("lead", True), ("nickel", False), ("nickel", True),
        ("silver", False), ("silver", True), ("sulfur", False), ("sulfur", True),
        ("tin", False), ("tin", True), ("zinc", False), ("zinc", True),
    ]
    for metal, is_ds in ore_defs:
        col = RC_COLORS[metal]
        if is_ds:
            img = ca._block_stone(ca._hash_bytes(f"rc:ds:{metal}"), (74, 76, 82))
            px = img.load()
            sd = ca._hash_bytes(f"rc:dso:{metal}")
            for i in range(6):
                cx = 2 + (sd[(i * 2 + 1) % len(sd)] % 12)
                cy = 2 + (sd[(i * 2 + 2) % len(sd)] % 12)
                for dx, dy in ((0, 0), (1, 0), (0, 1)):
                    px[min(14, cx + dx), min(14, cy + dy)] = ca._tint(col, 1.22 if dx == 0 else 0.94)
            save(f"deepslate_{metal}_ore", img)
        else:
            save(f"{metal}_ore", ca._block_ore(ca._hash_bytes(f"rc:ore:{metal}"), col))
    # sandstone saltpeter & netherrack firestone
    sp = ca._block_stone(ca._hash_bytes("rc:sp"), (214, 198, 154))
    p = sp.load()
    for xy in ((3, 4), (4, 4), (9, 7), (10, 8), (5, 11), (12, 12)):
        p[xy[0], xy[1]] = (242, 240, 234, 255)
    save("saltpeter_ore", sp)
    fs = ca._block_stone(ca._hash_bytes("rc:fs"), (108, 46, 46))
    p = fs.load()
    for xy in ((3, 3), (4, 4), (9, 6), (10, 7), (6, 11), (7, 12)):
        p[xy[0], xy[1]] = ca._tint(RC_COLORS["firestone"], 1.25)
    save("firestone_ore", fs)

    # 5. Storage blocks, stones, tank walls/valves/gauges (17 PNGs — steel/iron tank reuse!)
    save("coal_coke_block", ca._block_stone(ca._hash_bytes("rc:ccb"), (42, 42, 48)))
    for metal in ("brass", "bronze", "invar", "lead", "nickel", "silver", "steel", "tin", "zinc"):
        save(f"{metal}_block", ca._block_metal(ca._hash_bytes(f"rc:mb:{metal}"), RC_COLORS[metal]))
    save("crushed_obsidian", ca._block_stone(ca._hash_bytes("rc:co"), (42, 32, 54)))
    save("quarried_stone", ca._block_bricks(ca._hash_bytes("rc:qs"), RC_COLORS["quarried"]))
    save("abyssal_stone", ca._block_bricks(ca._hash_bytes("rc:as"), RC_COLORS["abyssal"]))
    save("white_iron_tank_wall", ca._block_metal(ca._hash_bytes("rc:witw"), RC_COLORS["white_tank"]))
    save("white_iron_tank_valve", _tex_tank_valve(ca._hash_bytes("rc:witv"), RC_COLORS["white_tank"]))
    save("white_tank_gauge", ca._block_glass(ca._hash_bytes("rc:wtg"), RC_COLORS["white_tank"]))
    save("white_steel_tank_wall", ca._block_metal(ca._hash_bytes("rc:wstw"), (174, 180, 188)))

    return len(list(tex_dir.glob("*.png")))


def _track_tex_pair(bid: str) -> tuple[str, str]:
    b = f"{NS}:block"
    mapping = {
        "strap_iron_track": ("track_standard", "track_standard"),
        "abandoned_track": ("track_abandoned", "track_abandoned"),
        "reinforced_track": ("track_reinforced", "track_reinforced"),
        "high_speed_track": ("track_high_speed", "track_high_speed"),
        "high_speed_electric_track": ("track_electric", "track_electric"),
        "electric_track": ("track_electric", "track_electric"),
        "iron_buffer_stop_track": ("track_reinforced", "track_reinforced"),
        "iron_turnout_track": ("track_switch", "track_switch"),
        "iron_wye_track": ("track_switch", "track_switch"),
        "iron_junction_track": ("track_switch", "track_switch"),
        "iron_booster_track": ("track_booster_off", "track_booster_on"),
        "high_speed_booster_track": ("track_booster_off", "track_booster_on"),
        "high_speed_transition_track": ("track_booster_off", "track_booster_on"),
        "iron_launcher_track": ("track_booster_off", "track_booster_on"),
        "iron_one_way_track": ("track_booster_off", "track_booster_on"),
        "iron_locking_track": ("track_booster_off", "track_booster_on"),
        "iron_throttle_track": ("track_booster_off", "track_booster_on"),
        "iron_control_track": ("track_booster_off", "track_booster_on"),
        "iron_gated_track": ("track_booster_off", "track_booster_on"),
        "iron_locomotive_track": ("track_booster_off", "track_booster_on"),
        "elevator_track": ("track_force_off", "track_force_on"),
        "force_track": ("track_force_off", "track_force_on"),
        "iron_activator_track": ("track_activator_off", "track_activator_on"),
        "iron_whistle_track": ("track_activator_off", "track_activator_on"),
        "iron_coupler_track": ("track_activator_off", "track_activator_on"),
        "iron_disembarking_track": ("track_activator_off", "track_activator_on"),
        "iron_embarking_track": ("track_activator_off", "track_activator_on"),
        "iron_dumping_track": ("track_activator_off", "track_activator_on"),
        "iron_detector_track": ("track_detector_off", "track_detector_on"),
        "iron_routing_track": ("track_detector_off", "track_detector_on"),
    }
    off_t, on_t = mapping[bid]
    return f"{b}/{off_t}", f"{b}/{on_t}"


def _box_model(tex: str, frm: list[float], to: list[float]) -> dict[str, Any]:
    return {
        "parent": "minecraft:block/block",
        "textures": {"all": tex, "particle": tex},
        "elements": [{
            "from": frm, "to": to,
            "faces": {d: {"texture": "#all"} for d in ("down", "up", "north", "south", "west", "east")},
        }],
    }


def _cube_all(tex: str) -> dict[str, Any]:
    return {"parent": "minecraft:block/cube_all", "textures": {"all": tex}}


def _cube_bt(bottom: str, top: str, side: str) -> dict[str, Any]:
    return {"parent": "minecraft:block/cube_bottom_top", "textures": {"bottom": bottom, "top": top, "side": side}}


def build_models_and_blockstates(ns_dir: Path) -> dict[str, int]:
    b = f"{NS}:block"
    m_dir = ns_dir / "models" / "block"
    mi_dir = ns_dir / "models" / "item"
    bs_dir = ns_dir / "blockstates"
    items_dir = ns_dir / "items"

    n_models = 0
    for bid, tpl, *_ in BLOCKS:
        if tpl in ("minecraft:rail", "minecraft:powered_rail", "minecraft:activator_rail", "minecraft:detector_rail"):
            off_tex, on_tex = _track_tex_pair(bid)
            ca.write_json(m_dir / f"{bid}.json", {"parent": "minecraft:block/rail_flat", "textures": {"rail": off_tex}})
            n_models += 1
            variants: dict[str, Any] = {}
            if tpl == "minecraft:rail":
                for shape in ALL_RAIL_SHAPES:
                    entry: dict[str, Any] = {"model": f"{NS}:block/{bid}"}
                    if shape in ("east_west", "ascending_east", "ascending_west", "south_west", "north_east"):
                        entry["y"] = 90
                    variants[f"shape={shape}"] = entry
            else:
                ca.write_json(m_dir / f"{bid}_on.json", {"parent": "minecraft:block/rail_flat", "textures": {"rail": on_tex}})
                n_models += 1
                for pval, mref in (("false", f"{NS}:block/{bid}"), ("true", f"{NS}:block/{bid}_on")):
                    for shape in ALL_RAIL_SHAPES:
                        entry = {"model": mref}
                        if shape in ("east_west", "ascending_east", "ascending_west", "south_west", "north_east"):
                            entry["y"] = 90
                        variants[f"powered={pval},shape={shape}"] = entry
            ca.write_json(bs_dir / f"{bid}.json", {"variants": variants})
            ca.write_json(mi_dir / f"{bid}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": off_tex}})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}})
            continue

        # Non-rail blocks
        if bid == "crusher":
            m = _cube_bt(f"{b}/crusher_side", f"{b}/crusher_top", f"{b}/crusher_side")
        elif bid == "manual_rolling_machine":
            m = _cube_bt(f"{b}/rolling_wood", f"{b}/crusher_top", f"{b}/rolling_wood")
        elif bid in ("powered_rolling_machine", "steam_oven", "steam_turbine"):
            m = _cube_bt(f"{b}/crusher_side", f"{b}/crusher_top", f"{b}/steam_machine")
        elif bid == "low_pressure_steam_boiler_tank":
            m = _cube_all(f"{b}/boiler_lp")
        elif bid == "high_pressure_steam_boiler_tank":
            m = _cube_all(f"{b}/boiler_hp")
        elif bid == "solid_fueled_firebox":
            m = _cube_bt(f"{b}/crusher_side", f"{b}/crusher_side", f"{b}/firebox_solid")
        elif bid == "fluid_fueled_firebox":
            m = _cube_bt(f"{b}/crusher_side", f"{b}/crusher_side", f"{b}/firebox_fluid")
        elif bid == "void_chest":
            m = _box_model(f"{b}/void_chest", [1, 0, 1], [15, 14, 15])
            ca.write_json(m_dir / "rc_void_chest.json", m)
            n_models += 1
            ca.write_json(bs_dir / f"{bid}.json", {"variants": {"": {"model": f"{NS}:block/rc_void_chest"}}})
            ca.write_json(mi_dir / f"{bid}.json", {"parent": f"{NS}:block/rc_void_chest"})
            ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/rc_void_chest"}})
            continue
        elif bid in ("world_spike", "personal_world_spike"):
            m = _cube_bt(f"{b}/crusher_side", f"{b}/signal_box_blue" if "personal" in bid else f"{b}/signal_box_amber", f"{b}/boiler_lp")
        elif bid == "chimney":
            m = _box_model(f"{b}/blast_furnace_bricks", [3, 0, 3], [13, 16, 13])
        elif bid in ("block_signal", "distant_signal", "token_signal"):
            face = "signal_box_red" if bid == "block_signal" else ("signal_box_amber" if bid == "distant_signal" else "signal_box_blue")
            m = _box_model(f"{b}/{face}", [4, 0, 4], [12, 16, 12])
        elif bid in ("signal_controller_box", "signal_receiver_box", "signal_capacitor_box", "signal_interlock_box", "signal_sequencer_box"):
            m = _box_model(f"{b}/signal_housing", [3, 0, 3], [13, 12, 13])
        elif bid.endswith("_detector"):
            kind = bid[:-len("_detector")]
            m = _cube_bt(f"{b}/crusher_side", f"{b}/crusher_side", f"{b}/det_{kind}")
        elif bid in ("switch_track_lever", "switch_track_motor"):
            m = _box_model(f"{b}/signal_box_amber" if "motor" in bid else f"{b}/signal_housing", [4, 0, 4], [12, 10, 12])
        elif bid == "white_iron_tank_gauge" or bid == "white_steel_tank_gauge":
            m = _cube_all(f"{b}/white_tank_gauge")
        elif bid == "white_steel_tank_valve":
            m = _cube_all(f"{b}/white_iron_tank_valve")
        else:
            m = _cube_all(f"{b}/{bid}")

        ca.write_json(m_dir / f"{bid}.json", m)
        n_models += 1
        ca.write_json(bs_dir / f"{bid}.json", {"variants": {"": {"model": f"{NS}:block/{bid}"}}})
        ca.write_json(mi_dir / f"{bid}.json", {"parent": f"{NS}:block/{bid}"})
        ca.write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bid}"}})

    return {"block_models": n_models}


def _rc_item_color(iid: str) -> tuple[int, int, int] | None:
    low = iid.lower()
    for key in ("steel", "bronze", "brass", "invar", "lead", "nickel", "silver", "tin", "zinc", "sulfur", "saltpeter", "firestone"):
        if key in low:
            return RC_COLORS[key]
    if "creosote" in low or "wooden" in low:
        return RC_COLORS["creosote"]
    if "coal" in low or "charcoal" in low or "obsidian" in low or "slag" in low:
        return (54, 54, 62)
    if "diamond" in low:
        return (92, 222, 214)
    if "netherite" in low:
        return (68, 60, 64)
    if "gold" in low:
        return (236, 198, 62)
    if "signal" in low or "whistle" in low:
        return RC_COLORS["signal_red"]
    return RC_COLORS["iron"]


def _rc_item_cat(iid: str) -> str:
    low = iid.lower()
    if "crowbar" in low:
        return "pickaxe"
    if "tunnel_bore_head" in low:
        return "gear"
    if "railbed" in low or "tie" in low:
        return "planks"
    if "rail" in low or "rebar" in low or "whistle" in low:
        return "rod"
    if "ticket" in low or "routing" in low:
        return "book"
    if "goggles" in low:
        return "helmet"
    if "overalls" in low:
        return "leggings"
    if "turbine_blade" in low or "turbine_rotor" in low:
        return "gear"
    if "turbine_disk" in low:
        return "plate"
    if "charge_meter" in low or "tuner" in low or "surveyor" in low:
        return "orb"
    if "firestone" in low:
        return "gem"
    if "coal_coke" in low or "slag" in low:
        return "raw_ore"
    return ca.infer_category(iid, is_block=False)


def build_item_assets(ns_dir: Path) -> int:
    tex_dir = ns_dir / "textures" / "item"
    mi_dir = ns_dir / "models" / "item"
    items_dir = ns_dir / "items"
    for iid, _tpl in ITEMS:
        cat = _rc_item_cat(iid)
        col = _rc_item_color(iid)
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


def write_clean_room_data() -> dict[str, int]:
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    ns_dir = data_dir / NS
    horizon_dir = ns_dir / "horizon"

    for bid, template, hardness, res, sound_block, requires_tool, occludes in BLOCKS:
        obj: dict[str, Any] = {
            "template": template,
            "item": True,
            "properties": {
                "hardness": hardness,
                "explosion_resistance": res,
                "sounds": sound_block,
                "requires_tool": requires_tool,
                "occludes": occludes,
            },
        }
        if bid in BLOCK_COMPONENTS:
            obj["components"] = BLOCK_COMPONENTS[bid]
        ca.write_json(horizon_dir / "block" / f"{bid}.json", obj)

    for iid, template in ITEMS:
        obj = {"template": template}
        if iid in ITEM_COMPONENTS:
            obj["components"] = ITEM_COMPONENTS[iid]
        if iid in ITEM_CRAFTING_REMAINDERS:
            obj["crafting_remainder"] = ITEM_CRAFTING_REMAINDERS[iid]
        ca.write_json(horizon_dir / "item" / f"{iid}.json", obj)

    tab_items = [f"{NS}:{iid}" for iid, _ in ITEMS] + [f"{NS}:{bid}" for bid, *_ in BLOCKS]
    ca.write_json(horizon_dir / "creative_tab" / f"{NS}.json", {
        "title": "Railcraft Reborn",
        "icon": f"{NS}:iron_crowbar",
        "items": tab_items,
    })

    lt_count = 0
    for bid, *_ in BLOCKS:
        if bid in ORE_DUST_DROPS:
            lt: dict[str, Any] = {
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
                                "name": ORE_DUST_DROPS[bid],
                            },
                        ],
                    }],
                    "rolls": 1,
                }],
                "random_sequence": f"{NS}:blocks/{bid}",
            }
        else:
            lt = {
                "type": "minecraft:block",
                "pools": [{
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                    "rolls": 1,
                }],
                "random_sequence": f"{NS}:blocks/{bid}",
            }
        ca.write_json(ns_dir / "loot_table" / "blocks" / f"{bid}.json", lt)
        lt_count += 1

    recipe_count = 0
    for small, large in STORAGE_BLOCK_RECIPES:
        ca.write_json(ns_dir / "recipe" / f"{large}_from_{small}.json", {
            "type": "minecraft:crafting_shaped",
            "category": "building" if large.endswith("_block") else "misc",
            "key": {"#": f"{NS}:{small}"},
            "pattern": ["###", "###", "###"],
            "result": {"id": f"{NS}:{large}"},
        })
        ca.write_json(ns_dir / "recipe" / f"{small}_from_{large}.json", {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:{large}"],
            "result": {"count": 9, "id": f"{NS}:{small}"},
        })
        recipe_count += 2

    return {"blocks": len(BLOCKS), "items": len(ITEMS), "loot_tables": lt_count, "recipes": recipe_count}


def main() -> None:
    data_counts = write_clean_room_data()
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
    n_items = build_item_assets(ns_dir)

    lang: dict[str, str] = {f"itemGroup.{NS}": "Railcraft Reborn", f"itemGroup.{NS}.{NS}": "Railcraft Reborn"}
    for bid, *_ in BLOCKS:
        lang[f"block.{NS}.{bid}"] = ca.title_case_id(bid)
    for iid, _ in ITEMS:
        lang[f"item.{NS}.{iid}"] = ca.title_case_id(iid)
    ca.write_json(ns_dir / "lang" / "en_us.json", dict(sorted(lang.items())))

    print(
        f"[CLEAN_ROOM_ORIGINAL] railcraft: {data_counts['blocks']} blocks, {n_items} standalone items "
        f"({data_counts['blocks']+n_items} total), {data_counts['loot_tables']} loot tables, "
        f"{data_counts['recipes']} recipes, {b_pngs} unique block PNGs, "
        f"{mb['block_models']} block models, {len(lang)} lang keys (0 [[jar]] refs)."
    )


if __name__ == "__main__":
    main()
