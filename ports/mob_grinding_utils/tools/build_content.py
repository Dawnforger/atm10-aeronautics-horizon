#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and asset declarations for Mob Grinding Utils.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Upstream visual/audio assets are layered passively from the player's local jar via
  `[[jar]]` in `mod/horizon-mod.toml` (`take = ["assets/mob_grinding_utils"]`).
- Emits minimal 26.4.1 `assets/mob_grinding_utils/items/<id>.json` item-model bindings.
- Emits clean-room parent shims (`block/block`, `block/cube`, `block/cube_all`, `item/generated`)
  so unqualified vanilla model refs resolve cleanly in static audits and strict loaders.
- Emits clean-room procedural 16x16 PNGs + static 3D element models/blockstates/item models for:
  - the 5 blocks whose upstream blockstate pointed to invisible `block/blank` (`saw`, `tank`,
    `jumbo_tank`, `tank_sink`, `xpsolidifier`),
  - `dreadful_dirt` and `delightful_dirt` (vibrant colored turf instead of untinted gray grass),
  - `spikes` (explicit `minecraft:block/iron_block` texture),
  - blocks whose upstream blockstate variant keys do not match our Horizon template properties.
- Registers all clean-room PNGs in `assets/minecraft/atlases/blocks.json`.
- Emits clean-room Horizon registry declarations (`data/mob_grinding_utils/horizon/**`),
  accurate block loot tables (including Silk Touch dirt + `ender_inhibitor_off -> on`),
  upstream-matched crafting recipes, tags, and damage types.
"""
from __future__ import annotations

import json
import shutil
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mob_grinding_utils"

# 20 blocks from Mob Grinding Utils (exact IDs verified against ModBlocks.class).
# Format: (id, template, sounds_block_id, hardness, explosion_resistance, occludes, random_ticks, light)
BLOCKS: list[tuple[str, str, str, float, float, bool, bool, int]] = [
    ("fan", "minecraft:dispenser", "minecraft:iron_block", 10.0, 2000.0, True, False, 0),
    ("saw", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("absorption_hopper", "minecraft:hopper", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("spikes", "minecraft:iron_block", "minecraft:iron_block", 5.0, 2000.0, False, False, 0),
    ("tank", "minecraft:glass", "minecraft:glass", 10.0, 2000.0, False, False, 0),
    ("tank_sink", "minecraft:glass", "minecraft:glass", 10.0, 2000.0, False, False, 0),
    ("jumbo_tank", "minecraft:glass", "minecraft:glass", 10.0, 2000.0, False, False, 0),
    ("xp_tap", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("wither_muffler", "minecraft:white_wool", "minecraft:white_wool", 10.0, 2000.0, True, False, 0),
    ("dragon_muffler", "minecraft:white_wool", "minecraft:white_wool", 10.0, 2000.0, True, False, 0),
    ("dark_oak_stone", "minecraft:stone", "minecraft:stone", 10.0, 2000.0, True, False, 0),
    ("entity_conveyor", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("ender_inhibitor_on", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 4),
    ("ender_inhibitor_off", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("tinted_glass", "minecraft:tinted_glass", "minecraft:glass", 10.0, 2000.0, False, False, 0),
    ("xpsolidifier", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("dreadful_dirt", "minecraft:dirt", "minecraft:grass_block", 10.0, 2000.0, True, True, 0),
    ("delightful_dirt", "minecraft:dirt", "minecraft:grass_block", 10.0, 2000.0, True, True, 0),
    ("solid_xp_block", "minecraft:lime_stained_glass", "minecraft:slime_block", 10.0, 2000.0, True, False, 4),
    ("entity_spawner", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, True, False, 0),
]

# 25 standalone items (fluid_xp_bucket is generated automatically by horizon/fluid/fluid_xp.json world.bucket=true).
ITEMS: list[dict] = [
    {"id": "fan_upgrade_width", "template": "minecraft:feather", "max_stack_size": 64},
    {"id": "fan_upgrade_height", "template": "minecraft:feather", "max_stack_size": 64},
    {"id": "fan_upgrade_speed", "template": "minecraft:feather", "max_stack_size": 64},
    {"id": "absorption_upgrade", "template": "minecraft:ender_pearl", "max_stack_size": 64},
    {"id": "saw_upgrade_arthropod", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_beheading", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_fire", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_looting", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_sharpness", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_smite", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "mob_swab", "template": "minecraft:stick", "max_stack_size": 1},
    {"id": "mob_swab_used", "template": "minecraft:stick", "max_stack_size": 1},
    {"id": "gm_chicken_feed", "template": "minecraft:wheat_seeds", "max_stack_size": 1},
    {"id": "gm_chicken_feed_cursed", "template": "minecraft:wheat_seeds", "max_stack_size": 1},
    {"id": "nutritious_chicken_feed", "template": "minecraft:wheat_seeds", "max_stack_size": 1},
    {"id": "null_sword", "template": "minecraft:iron_sword", "max_stack_size": 1},
    {"id": "rotten_egg", "template": "minecraft:egg", "max_stack_size": 16},
    {"id": "golden_egg", "template": "minecraft:egg", "max_stack_size": 16},
    {"id": "solid_xp_mould_blank", "template": "minecraft:clay_ball", "max_stack_size": 64},
    {"id": "solid_xp_mould_baby", "template": "minecraft:clay_ball", "max_stack_size": 64},
    {
        "id": "solid_xp_baby",
        "template": "minecraft:sweet_berries",
        "max_stack_size": 64,
        "components": {
            "minecraft:food": {"nutrition": 2, "saturation": 0.4, "can_always_eat": True},
        },
    },
    {"id": "xp_solidifier_upgrade", "template": "minecraft:sugar", "max_stack_size": 64},
    {"id": "spawner_upgrade_width", "template": "minecraft:blaze_powder", "max_stack_size": 64},
    {"id": "spawner_upgrade_height", "template": "minecraft:blaze_powder", "max_stack_size": 64},
    {"id": "monocle", "template": "minecraft:chainmail_helmet", "max_stack_size": 1},
]

# Clean-room crafting recipes matched 1:1 to upstream mob_grinding_utils-1.1.10+mc1.21.1.jar
# (custom mob_grinding_utils:fluid ingredients adapted to mob_grinding_utils:fluid_xp_bucket).
SHAPED_RECIPES: dict[str, dict] = {
    "recipe_absorption_hopper": {
        "pattern": [" E ", " O ", "OHO"],
        "key": {"E": "minecraft:ender_eye", "O": "#c:obsidians", "H": "minecraft:hopper"},
        "result": (f"{NS}:absorption_hopper", 1),
    },
    "recipe_absorbtion_upgrade": {
        "pattern": [" E ", "ERE", "OHO"],
        "key": {"E": "#c:ender_pearls", "R": "#c:dusts/redstone", "O": "#c:obsidians", "H": "minecraft:hopper"},
        "result": (f"{NS}:absorption_upgrade", 1),
    },
    "recipe_cursed_feed": {
        "pattern": ["BEB", "RSX", "BGB"],
        "key": {
            "B": f"{NS}:fluid_xp_bucket",
            "E": "minecraft:spider_eye",
            "G": "#c:gunpowders",
            "R": "minecraft:rotten_flesh",
            "S": "#c:seeds",
            "X": "#c:bones",
        },
        "result": (f"{NS}:gm_chicken_feed_cursed", 1),
    },
    "recipe_nutritious_feed": {
        "pattern": ["BCB", "PSX", "BWB"],
        "key": {
            "B": f"{NS}:fluid_xp_bucket",
            "C": "minecraft:carrot",
            "P": "minecraft:potato",
            "S": "#c:seeds",
            "W": "minecraft:wheat",
            "X": "minecraft:beetroot",
        },
        "result": (f"{NS}:nutritious_chicken_feed", 1),
    },
    "recipe_dragon_muffler": {
        "pattern": ["WWW", "WEW", "WWW"],
        "key": {"W": "#minecraft:wool", "E": "minecraft:dragon_egg"},
        "result": (f"{NS}:dragon_muffler", 1),
    },
    "recipe_wither_muffler": {
        "pattern": ["WWW", "WSW", "WWW"],
        "key": {"W": "#minecraft:wool", "S": "minecraft:wither_skeleton_skull"},
        "result": (f"{NS}:wither_muffler", 1),
    },
    "recipe_ender_inhibitor": {
        "pattern": [" R ", "IEI", " G "],
        "key": {"R": "#c:dusts/redstone", "I": "#c:ingots/iron", "E": "minecraft:ender_eye", "G": "#c:dusts/glowstone"},
        "result": (f"{NS}:ender_inhibitor_on", 1),
    },
    "recipe_entity_conveyor": {
        "pattern": [" S ", "IRI", "ISI"],
        "key": {"S": "#c:slime_balls", "I": "#c:ingots/iron", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:entity_conveyor", 6),
    },
    "recipe_entity_spawner": {
        "pattern": ["EEE", "XRX", "IPI"],
        "key": {
            "E": "minecraft:ender_eye",
            "X": f"{NS}:solid_xp_block",
            "R": "#c:storage_blocks/redstone",
            "I": "#c:storage_blocks/iron",
            "P": "minecraft:piston",
        },
        "result": (f"{NS}:entity_spawner", 1),
    },
    "recipe_fan": {
        "pattern": ["SIS", "IRI", "SIS"],
        "key": {"S": "minecraft:stone_slab", "I": "#c:ingots/iron", "R": "#c:storage_blocks/redstone"},
        "result": (f"{NS}:fan", 1),
    },
    "recipe_fan_upgrade_height": {
        "pattern": ["IFI", " F ", "IFI"],
        "key": {"I": "#c:ingots/iron", "F": "#c:feathers"},
        "result": (f"{NS}:fan_upgrade_height", 1),
    },
    "recipe_fan_upgrade_speed": {
        "pattern": ["FIF", "IRI", "FIF"],
        "key": {"F": "#c:feathers", "I": "#c:ingots/iron", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:fan_upgrade_speed", 1),
    },
    "recipe_fan_upgrade_width": {
        "pattern": ["I I", "FFF", "I I"],
        "key": {"I": "#c:ingots/iron", "F": "#c:feathers"},
        "result": (f"{NS}:fan_upgrade_width", 1),
    },
    "recipe_saw": {
        "pattern": ["SDS", "VRV", "DID"],
        "key": {
            "S": "minecraft:iron_sword",
            "D": "#c:gems/diamond",
            "V": f"{NS}:spikes",
            "R": "#c:storage_blocks/redstone",
            "I": "#c:storage_blocks/iron",
        },
        "result": (f"{NS}:saw", 1),
    },
    "recipe_saw_upgrade_arthropod": {
        "pattern": ["GSG", "SRS", "GSG"],
        "key": {"G": "#c:nuggets/gold", "S": "minecraft:spider_eye", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_arthropod", 1),
    },
    "recipe_saw_upgrade_beheading": {
        "pattern": ["GHG", "IRI", "GHG"],
        "key": {
            "G": "#c:nuggets/gold",
            "H": "minecraft:golden_helmet",
            "I": "minecraft:iron_helmet",
            "R": "#c:dusts/redstone",
        },
        "result": (f"{NS}:saw_upgrade_beheading", 1),
    },
    "recipe_saw_upgrade_fire": {
        "pattern": ["GFG", "FRF", "GFG"],
        "key": {"G": "#c:nuggets/gold", "F": "minecraft:flint_and_steel", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_fire", 1),
    },
    "recipe_saw_upgrade_looting": {
        "pattern": ["GLG", "LRL", "GLG"],
        "key": {"G": "#c:nuggets/gold", "L": "#c:dyes/blue", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_looting", 1),
    },
    "recipe_saw_upgrade_sharpness": {
        "pattern": ["GSG", "SRS", "GSG"],
        "key": {"G": "#c:nuggets/gold", "S": "minecraft:iron_sword", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_sharpness", 1),
    },
    "recipe_saw_upgrade_smite": {
        "pattern": ["GFG", "FRF", "GFG"],
        "key": {"G": "#c:nuggets/gold", "F": "minecraft:rotten_flesh", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_smite", 1),
    },
    "recipe_spikes": {
        "pattern": [" S ", "SIS"],
        "key": {"S": "minecraft:iron_sword", "I": "#c:storage_blocks/iron"},
        "result": (f"{NS}:spikes", 1),
    },
    "recipe_tank": {
        "pattern": ["IGI", "GGG", "IGI"],
        "key": {"I": "#c:ingots/iron", "G": "#c:glass_blocks"},
        "result": (f"{NS}:tank", 1),
    },
    "recipe_jumbotank": {
        "pattern": ["ITI", "T T", "ITI"],
        "key": {"I": "#c:ingots/iron", "T": f"{NS}:tank"},
        "result": (f"{NS}:jumbo_tank", 1),
    },
    "recipe_tank_sink": {
        "pattern": [" I ", "EHE", " T "],
        "key": {"I": "minecraft:iron_bars", "E": "minecraft:ender_eye", "H": "minecraft:hopper", "T": f"{NS}:tank"},
        "result": (f"{NS}:tank_sink", 1),
    },
    "recipe_xp_tap": {
        "pattern": ["O ", "II", "I "],
        "key": {"O": "#c:obsidians", "I": "#c:ingots/iron"},
        "result": (f"{NS}:xp_tap", 1),
    },
    "recipe_tintedglass": {
        "pattern": ["CGC", "GCG", "CGC"],
        "key": {"C": "#minecraft:coals", "G": "#c:glass_blocks"},
        "result": (f"{NS}:tinted_glass", 4),
    },
    "recipe_mob_swab": {
        "pattern": ["  W", " S ", "W  "],
        "key": {"W": "#minecraft:wool", "S": "#c:rods/wooden"},
        "result": (f"{NS}:mob_swab", 1),
    },
    "recipe_mould_blank": {
        "pattern": ["XXX", "XBX", "XXX"],
        "key": {"X": "#c:nuggets/gold", "B": f"{NS}:fluid_xp_bucket"},
        "result": (f"{NS}:solid_xp_mould_blank", 1),
    },
    "recipe_solidifier": {
        "pattern": [" P ", "CHC", " T "],
        "key": {"P": "minecraft:piston", "C": f"{NS}:entity_conveyor", "H": "minecraft:hopper", "T": f"{NS}:tank"},
        "result": (f"{NS}:xpsolidifier", 1),
    },
    "recipe_xpsolidifier_upgrade": {
        "pattern": ["SRS", "BXB", "SRS"],
        "key": {"S": "minecraft:sugar", "R": "#c:dusts/redstone", "B": "minecraft:blaze_powder", "X": f"{NS}:fluid_xp_bucket"},
        "result": (f"{NS}:xp_solidifier_upgrade", 1),
    },
    "recipe_spawner_upgrade_height": {
        "pattern": ["EBE", "EXE", "EBE"],
        "key": {"E": "minecraft:egg", "B": "minecraft:blaze_powder", "X": f"{NS}:fluid_xp_bucket"},
        "result": (f"{NS}:spawner_upgrade_height", 1),
    },
    "recipe_spawner_upgrade_width": {
        "pattern": ["EEE", "BXB", "EEE"],
        "key": {"E": "minecraft:egg", "B": "minecraft:blaze_powder", "X": f"{NS}:fluid_xp_bucket"},
        "result": (f"{NS}:spawner_upgrade_width", 1),
    },
}

SHAPELESS_RECIPES: dict[str, dict] = {
    "recipe_mould_baby_upgrade": {
        "ingredients": [f"{NS}:solid_xp_mould_blank"],
        "result": (f"{NS}:solid_xp_mould_baby", 1),
    },
    "recipe_mould_reset": {
        "ingredients": [f"{NS}:solid_xp_mould_baby"],
        "result": (f"{NS}:solid_xp_mould_blank", 1),
    },
    "recipe_xp_block": {
        "ingredients": [f"{NS}:solid_xp_baby"] * 9,
        "result": (f"{NS}:solid_xp_block", 1),
    },
    "recipe_xp_block_uncraft": {
        "ingredients": [f"{NS}:solid_xp_block"],
        "result": (f"{NS}:solid_xp_baby", 9),
    },
    "recipe_tank_reset": {
        "ingredients": [f"{NS}:tank"],
        "result": (f"{NS}:tank", 1),
    },
    "recipe_tank_sink_reset": {
        "ingredients": [f"{NS}:tank_sink"],
        "result": (f"{NS}:tank_sink", 1),
    },
    "recipe_jumbo_tank_reset": {
        "ingredients": [f"{NS}:jumbo_tank"],
        "result": (f"{NS}:jumbo_tank", 1),
    },
    "recipe_solidifier_reset": {
        "ingredients": [f"{NS}:xpsolidifier"],
        "result": (f"{NS}:xpsolidifier", 1),
    },
    "recipe_gm_chicken_feed_fallback": {
        "ingredients": ["#c:seeds", f"{NS}:mob_swab_used", f"{NS}:fluid_xp_bucket"],
        "result": (f"{NS}:gm_chicken_feed", 1),
    },
}


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_png_rgba(path: Path, pixels: list[list[tuple[int, int, int, int]]]) -> None:
    """Write a clean-room RGBA PNG with pure Python stdlib (no PIL required)."""
    height = len(pixels)
    width = len(pixels[0])
    raw = bytearray()
    for row in pixels:
        raw.append(0)
        for r, g, b, a in row:
            raw.extend((r & 255, g & 255, b & 255, a & 255))

    def chunk(ctype: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(ctype + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + ctype + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def noise(x: int, y: int, seed: int) -> int:
    v = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    v = ((v ^ (v >> 13)) * 1274126177) & 0xFFFFFFFF
    return (v ^ (v >> 16)) & 0xFF


def jitter(rgb: tuple[int, int, int], delta: int, alpha: int = 255) -> tuple[int, int, int, int]:
    return (
        max(0, min(255, rgb[0] + delta)),
        max(0, min(255, rgb[1] + delta)),
        max(0, min(255, rgb[2] + delta)),
        alpha,
    )


def make_turf_top(base: tuple[int, int, int], highlight: tuple[int, int, int], seed: int):
    grid = []
    for y in range(16):
        row = []
        for x in range(16):
            n = noise(x, y, seed)
            c = highlight if n > 195 else base
            row.append(jitter(c, (n % 21) - 10))
        grid.append(row)
    return grid


def make_turf_side(grass: tuple[int, int, int], dirt: tuple[int, int, int], seed: int):
    grid = []
    fringe = [2 + (noise(x, 0, seed + 17) % 3) for x in range(16)]
    for y in range(16):
        row = []
        for x in range(16):
            n = noise(x, y, seed + 31)
            if y < fringe[x]:
                row.append(jitter(grass, (n % 19) - 9))
            elif y == fringe[x]:
                row.append(jitter(dirt, -14))
            else:
                row.append(jitter(dirt, (n % 23) - 11))
        grid.append(row)
    return grid


def make_tank_side(frame: tuple[int, int, int], glass: tuple[int, int, int], accent: tuple[int, int, int], seed: int, thick: int = 1):
    grid = []
    for y in range(16):
        row = []
        for x in range(16):
            n = noise(x, y, seed)
            border = x < thick or x >= 16 - thick or y < thick or y >= 16 - thick
            if border:
                is_corner = (x < 2 or x >= 14) and (y < 2 or y >= 14)
                row.append(jitter(accent if is_corner else frame, (n % 13) - 6))
            elif (x + y) in (7, 8, 22):
                row.append(jitter((225, 250, 240), 0, 120))
            elif y in (3, 12) and x in (4, 11):
                row.append(jitter(accent, 0, 220))
            else:
                row.append(jitter(glass, (n % 9) - 4, 88))
        grid.append(row)
    return grid


def make_tank_top(frame: tuple[int, int, int], glass: tuple[int, int, int], accent: tuple[int, int, int], seed: int, port: bool = False):
    grid = []
    for y in range(16):
        row = []
        for x in range(16):
            n = noise(x, y, seed)
            border = x < 2 or x >= 14 or y < 2 or y >= 14
            center_port = port and 5 <= x <= 10 and 5 <= y <= 10
            if border:
                row.append(jitter(frame, (n % 13) - 6))
            elif center_port:
                inner = 6 <= x <= 9 and 6 <= y <= 9
                row.append(jitter((24, 34, 32) if inner else accent, (n % 9) - 4))
            else:
                row.append(jitter(glass, (n % 9) - 4, 100))
        grid.append(row)
    return grid


def make_saw_base():
    grid = []
    for y in range(16):
        row = []
        for x in range(16):
            n = noise(x, y, 701)
            border = x in (0, 15) or y in (0, 15)
            hazard = 1 <= y <= 3 and ((x + y) % 4 < 2)
            if border:
                row.append(jitter((48, 52, 60), (n % 11) - 5))
            elif hazard:
                row.append(jitter((208, 162, 42), (n % 11) - 5))
            elif 6 <= x <= 9 and 6 <= y <= 9:
                row.append(jitter((155, 38, 38), (n % 11) - 5))
            else:
                row.append(jitter((86, 92, 104), (n % 13) - 6))
        grid.append(row)
    return grid


def make_saw_blade():
    grid = []
    for y in range(16):
        row = []
        for x in range(16):
            dx = x - 7.5
            dy = y - 7.5
            r = (dx * dx + dy * dy) ** 0.5
            if r > 7.4:
                row.append((0, 0, 0, 0))
            elif r < 1.8:
                row.append((58, 62, 70, 255))
            elif r > 6.1:
                row.append((215, 224, 232, 255))
            else:
                n = noise(x, y, 733)
                stripe = ((x - y) % 3 == 0)
                row.append(jitter((168, 178, 190) if stripe else (130, 140, 154), (n % 11) - 5))
        grid.append(row)
    return grid


def make_solidifier_side():
    grid = []
    for y in range(16):
        row = []
        for x in range(16):
            n = noise(x, y, 809)
            border = x < 2 or x >= 14 or y < 2 or y >= 14
            window = 4 <= x <= 11 and 5 <= y <= 10
            if border:
                row.append(jitter((70, 76, 86), (n % 13) - 6))
            elif window:
                glow = (x + y) % 5 == 0
                row.append(jitter((130, 245, 92) if glow else (76, 198, 56), (n % 15) - 7))
            else:
                row.append(jitter((122, 130, 142), (n % 13) - 6))
        grid.append(row)
    return grid


def make_solidifier_top():
    grid = []
    for y in range(16):
        row = []
        for x in range(16):
            n = noise(x, y, 821)
            border = x < 2 or x >= 14 or y < 2 or y >= 14
            basin = 4 <= x <= 11 and 4 <= y <= 11
            if border:
                row.append(jitter((72, 78, 88), (n % 11) - 5))
            elif basin:
                row.append(jitter((86, 212, 62), (n % 17) - 8))
            else:
                row.append(jitter((134, 142, 154), (n % 11) - 5))
        grid.append(row)
    return grid


def write_clean_room_assets() -> None:
    """Emit clean-room parent shims, procedural PNGs, models, blockstates, and blocks atlas."""
    # 1. Parent shims for unqualified vanilla parent names used inside upstream jar models.
    cc.write_json(MOD_DIR / "assets" / NS / "models" / "block" / "block.json", {"parent": "minecraft:block/block"})
    cc.write_json(MOD_DIR / "assets" / NS / "models" / "block" / "cube.json", {"parent": "minecraft:block/cube"})
    cc.write_json(MOD_DIR / "assets" / NS / "models" / "block" / "cube_all.json", {"parent": "minecraft:block/cube_all"})
    cc.write_json(MOD_DIR / "assets" / NS / "models" / "item" / "generated.json", {"parent": "minecraft:item/generated"})

    # 2. Clean-room procedural 16x16 PNGs (never copied from upstream jar).
    tex_dir = MOD_DIR / "assets" / NS / "textures" / "block"
    mgu_textures = {
        "mgu_delightful_dirt_top": make_turf_top((92, 178, 66), (176, 214, 88), 101),
        "mgu_delightful_dirt_side": make_turf_side((98, 184, 68), (128, 92, 62), 107),
        "mgu_dreadful_dirt_top": make_turf_top((44, 24, 52), (82, 34, 68), 211),
        "mgu_dreadful_dirt_side": make_turf_side((56, 26, 58), (58, 42, 46), 223),
        "mgu_tank_side": make_tank_side((108, 118, 130), (146, 214, 152), (168, 182, 194), 307, thick=1),
        "mgu_tank_top": make_tank_top((108, 118, 130), (146, 214, 152), (168, 182, 194), 311, port=False),
        "mgu_jumbo_tank_side": make_tank_side((52, 58, 68), (108, 196, 128), (192, 166, 72), 401, thick=2),
        "mgu_jumbo_tank_top": make_tank_top((52, 58, 68), (108, 196, 128), (192, 166, 72), 409, port=False),
        "mgu_tank_sink_side": make_tank_side((44, 62, 64), (104, 218, 146), (62, 186, 138), 503, thick=2),
        "mgu_tank_sink_top": make_tank_top((44, 62, 64), (104, 218, 146), (62, 186, 138), 509, port=True),
        "mgu_saw_base": make_saw_base(),
        "mgu_saw_blade": make_saw_blade(),
        "mgu_xpsolidifier_side": make_solidifier_side(),
        "mgu_xpsolidifier_top": make_solidifier_top(),
        "mgu_xpsolidifier_bottom": make_turf_top((76, 82, 92), (96, 104, 116), 829),
    }
    for name, px in mgu_textures.items():
        write_png_rgba(tex_dir / f"{name}.png", px)

    # Register every clean-room PNG in assets/minecraft/atlases/blocks.json.
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": f"{NS}:block/{name}"}
                for name in sorted(mgu_textures)
            ]
        },
    )

    # 3. Clean-room block models replacing unqualified vanilla texture refs (`delightful_dirt`, `dreadful_dirt`, `spikes`).
    for dirt_id in ("delightful_dirt", "dreadful_dirt"):
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "block" / f"{dirt_id}.json",
            {
                "parent": "minecraft:block/cube_bottom_top",
                "textures": {
                    "bottom": "minecraft:block/dirt",
                    "top": f"{NS}:block/mgu_{dirt_id}_top",
                    "side": f"{NS}:block/mgu_{dirt_id}_side",
                    "particle": f"{NS}:block/mgu_{dirt_id}_side",
                },
            },
        )

    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "spikes.json",
        {
            "parent": "minecraft:block/block",
            "render_type": "cutout",
            "textures": {
                "iron": "minecraft:block/iron_block",
                "particle": "minecraft:block/iron_block",
            },
            "elements": [
                {
                    "from": [0, 0, 0],
                    "to": [16, 2, 16],
                    "faces": {
                        "down": {"texture": "#iron", "cullface": "down"},
                        "up": {"texture": "#iron"},
                        "north": {"texture": "#iron"},
                        "south": {"texture": "#iron"},
                        "west": {"texture": "#iron"},
                        "east": {"texture": "#iron"},
                    },
                },
                *[
                    {
                        "from": [cx - half, y0, cz - half],
                        "to": [cx + half, y1, cz + half],
                        "faces": {
                            "up": {"texture": "#iron"},
                            "north": {"texture": "#iron"},
                            "south": {"texture": "#iron"},
                            "west": {"texture": "#iron"},
                            "east": {"texture": "#iron"},
                        },
                    }
                    for cx, cz in ((4, 4), (12, 4), (4, 12), (12, 12), (8, 8))
                    for half, y0, y1 in ((2.5, 2, 7), (1.5, 7, 12), (0.75, 12, 16 if (cx, cz) == (8, 8) else 14))
                ],
            ],
        },
    )

    # 4. Clean-room 3D models + blockstates + item models for the 5 blocks that were invisible `block/blank` upstream.
    for tank_id in ("tank", "jumbo_tank", "tank_sink"):
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "block" / f"{tank_id}.json",
            {
                "parent": "minecraft:block/cube_bottom_top",
                "render_type": "translucent",
                "textures": {
                    "bottom": f"{NS}:block/mgu_{tank_id}_top",
                    "top": f"{NS}:block/mgu_{tank_id}_top",
                    "side": f"{NS}:block/mgu_{tank_id}_side",
                    "particle": f"{NS}:block/mgu_{tank_id}_side",
                },
            },
        )
        cc.write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{tank_id}.json",
            {"variants": {"": {"model": f"{NS}:block/{tank_id}"}}},
        )
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{tank_id}.json",
            {"parent": f"{NS}:block/{tank_id}"},
        )

    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "saw.json",
        {
            "parent": "minecraft:block/block",
            "render_type": "cutout",
            "textures": {
                "base": f"{NS}:block/mgu_saw_base",
                "blade": f"{NS}:block/mgu_saw_blade",
                "particle": f"{NS}:block/mgu_saw_base",
            },
            "elements": [
                {
                    "from": [2, 0, 2],
                    "to": [14, 10, 14],
                    "faces": {
                        "down": {"texture": "#base"},
                        "up": {"texture": "#base"},
                        "north": {"texture": "#base"},
                        "south": {"texture": "#base"},
                        "west": {"texture": "#base"},
                        "east": {"texture": "#base"},
                    },
                },
                {
                    "from": [7, 10, 7],
                    "to": [9, 13, 9],
                    "faces": {
                        "north": {"texture": "#base"},
                        "south": {"texture": "#base"},
                        "west": {"texture": "#base"},
                        "east": {"texture": "#base"},
                    },
                },
                {
                    "from": [1, 12, 1],
                    "to": [15, 13, 15],
                    "faces": {
                        "up": {"texture": "#blade"},
                        "down": {"texture": "#blade"},
                    },
                },
                {
                    "from": [1, 6, 7.5],
                    "to": [15, 15, 8.5],
                    "faces": {
                        "north": {"texture": "#blade"},
                        "south": {"texture": "#blade"},
                    },
                },
            ],
        },
    )
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "saw.json",
        {"variants": {"": {"model": f"{NS}:block/saw"}}},
    )
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "saw.json",
        {"parent": f"{NS}:block/saw"},
    )

    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "xpsolidifier.json",
        {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "bottom": f"{NS}:block/mgu_xpsolidifier_bottom",
                "top": f"{NS}:block/mgu_xpsolidifier_top",
                "side": f"{NS}:block/mgu_xpsolidifier_side",
                "particle": f"{NS}:block/mgu_xpsolidifier_side",
            },
        },
    )
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "xpsolidifier.json",
        {"variants": {"": {"model": f"{NS}:block/xpsolidifier"}}},
    )
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "xpsolidifier.json",
        {"parent": f"{NS}:block/xpsolidifier"},
    )

    # 5. Clean-room blockstates matching our actual Horizon block template properties so variants never fall back.
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "fan.json",
        {
            "variants": {
                "facing=down,triggered=false": {"model": f"{NS}:block/fan", "x": 90},
                "facing=up,triggered=false": {"model": f"{NS}:block/fan", "x": 270},
                "facing=north,triggered=false": {"model": f"{NS}:block/fan"},
                "facing=south,triggered=false": {"model": f"{NS}:block/fan", "y": 180},
                "facing=west,triggered=false": {"model": f"{NS}:block/fan", "y": 270},
                "facing=east,triggered=false": {"model": f"{NS}:block/fan", "y": 90},
                "facing=down,triggered=true": {"model": f"{NS}:block/fan_on", "x": 90},
                "facing=up,triggered=true": {"model": f"{NS}:block/fan_on", "x": 270},
                "facing=north,triggered=true": {"model": f"{NS}:block/fan_on"},
                "facing=south,triggered=true": {"model": f"{NS}:block/fan_on", "y": 180},
                "facing=west,triggered=true": {"model": f"{NS}:block/fan_on", "y": 270},
                "facing=east,triggered=true": {"model": f"{NS}:block/fan_on", "y": 90},
            }
        },
    )
    flat_variant_blocks = {
        "tinted_glass": f"{NS}:block/tinted_glass_c0",
        "ender_inhibitor_on": f"{NS}:block/ender_inhibitor_on",
        "ender_inhibitor_off": f"{NS}:block/ender_inhibitor_off",
        "dragon_muffler": f"{NS}:block/dragon_muffler",
        "wither_muffler": f"{NS}:block/wither_muffler",
        "entity_conveyor": f"{NS}:block/entity_conveyor",
        "spikes": f"{NS}:block/spikes",
        "xp_tap": f"{NS}:block/xp_tap",
        "entity_spawner": f"{NS}:block/entity_spawner",
    }
    for bid, model in flat_variant_blocks.items():
        cc.write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": model}}},
        )


def build_loot_table(bid: str) -> dict:
    """Return upstream-matched MC 26.4.1 loot table JSON for `bid`."""
    if bid == "ender_inhibitor_off":
        return {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:ender_inhibitor_on"}],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"{NS}:blocks/{bid}",
        }
    if bid in ("dreadful_dirt", "delightful_dirt"):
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
                                    "condition": {"type": "minecraft:survives_explosion"},
                                    "name": "minecraft:dirt",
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


def main() -> None:
    # Start clean so stale files never linger.
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    # 0. Clean-room asset fixes (shims, procedural PNGs, atlas, models, blockstates).
    write_clean_room_assets()

    # 1. Blocks
    for bid, template, sounds, hardness, resistance, occludes, random_ticks, light in BLOCKS:
        props: dict = {
            "hardness": hardness,
            "explosion_resistance": resistance,
            "sounds": sounds,
            "requires_tool": False,
            "light": light,
            "occludes": occludes,
        }
        if random_ticks:
            props["random_ticks"] = True
        decl: dict = {
            "template": template,
            "item": True,
            "properties": props,
        }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", decl)
        cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json", build_loot_table(bid))
        cc.write_item_definition(MOD_DIR, NS, bid, f"{NS}:item/{bid}")

    # 2. Fluid (creates mob_grinding_utils:fluid_xp + mob_grinding_utils:fluid_xp_bucket)
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "fluid" / "fluid_xp.json",
        {
            "tint": 0xFF66FF33,
            "world": {
                "tick_delay": 5,
                "drop_off": 1,
                "slope_find_distance": 4,
                "source_conversion": False,
                "bucket": True,
            },
        },
    )
    cc.write_item_definition(MOD_DIR, NS, "fluid_xp_bucket", f"{NS}:item/fluid_xp_bucket")

    # 3. Standalone items
    for spec in ITEMS:
        iid = spec["id"]
        decl = {k: v for k, v in spec.items() if k != "id"}
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json", decl)
        cc.write_item_definition(MOD_DIR, NS, iid, f"{NS}:item/{iid}")

    # 4. Creative tab
    tab_items = [f"{NS}:{b[0]}" for b in BLOCKS] + [f"{NS}:fluid_xp_bucket"] + [f"{NS}:{i['id']}" for i in ITEMS]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": f"itemGroup.{NS}",
            "icon": f"{NS}:saw",
            "items": tab_items,
        },
    )

    # 5. Clean-room recipes (MC 26.4.1 flat string ingredients)
    for rname, r in SHAPED_RECIPES.items():
        res_id, res_count = r["result"]
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{rname}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": r["pattern"],
                "key": r["key"],
                "result": {"id": res_id, "count": res_count},
            },
        )
    for rname, r in SHAPELESS_RECIPES.items():
        res_id, res_count = r["result"]
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{rname}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": r["ingredients"],
                "result": {"id": res_id, "count": res_count},
            },
        )

    # 6. Damage type
    cc.write_json(
        MOD_DIR / "data" / NS / "damage_type" / "spikes.json",
        {
            "exhaustion": 1.0,
            "message_id": "spikes",
            "scaling": "when_caused_by_living_non_player",
        },
    )

    # 7. Tags (own namespace + minecraft + c tags)
    block_ids = [f"{NS}:{b[0]}" for b in BLOCKS]
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "dragon_immune.json", {"values": block_ids})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "wither_immune.json", {"values": block_ids})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json", {"values": block_ids})
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "damage_type" / "bypasses_armor.json",
        {"values": [{"id": f"{NS}:spikes", "required": False}]},
    )
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "fluid" / "experience.json", {"values": [f"{NS}:fluid_xp"]})
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "fluid" / "xpjuice.json", {"values": [f"{NS}:fluid_xp"]})
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_swab.json",
        {"values": ["minecraft:wither", "minecraft:ender_dragon"]},
    )
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_spawn.json", {"values": []})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_dirt_spawn.json", {"values": []})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_dreadful_spawn.json", {"values": []})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_delightful_spawn.json", {"values": []})
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "worldgen" / "biome" / "passive_override.json",
        {"values": ["#c:is_cave", "#minecraft:is_river"]},
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "worldgen" / "biome" / "hostile_override.json",
        {"values": []},
    )

    print(
        f"[ARR_USE_JAR] Generated clean-room content: blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"fluids=1 shaped={len(SHAPED_RECIPES)} shapeless={len(SHAPELESS_RECIPES)} "
        f"item_bindings={len(BLOCKS) + len(ITEMS) + 1} (zero upstream assets copied)"
    )


if __name__ == "__main__":
    main()
