#!/usr/bin/env python3
"""Generate mod/assets, mod/data, and mod/src/optional_data.rs for AllTheCompressed.

Asset policy: PERMISSIVE_EXTRACT (upstream license: MIT, author: Pdiddy973).

What this script does:
- Extracts all assets from `assets/allthecompressed/` (blockstates, models, textures, lang)
  and generates Horizon 26.4.1 `assets/allthecompressed/items/<id>.json` item definitions
  for all 1,794 blocks.
- Generates original, policy-safe procedural 16x16 RGBA fallback base textures under
  `assets/allthecompressed/textures/block/compat/` for the 104 modded-parent families
  (936 blocks) whose upstream models reference external mods (including ARR mods), and
  rewrites those model references cleanly while keeping upstream `layer_1..9` overlays
  so zero missing-texture pink/black cubes render standalone.
- Emits `assets/minecraft/atlases/blocks.json` registering every texture in
  `assets/allthecompressed/textures/block/`.
- Generates `data/allthecompressed/horizon/block/<id>.json` for all 1,794 blocks
  (3 base blocks + 199 families x 9 tiers) using single-state safe vanilla templates,
  plus MC 26.4.1 `minecraft:cooking_fuel` components for the 11 fuel entries.
- Normalizes all 1,794 block loot tables to MC 26.4.1 schema (integer `rolls`, no
  `bonus_rolls: 0.0`, `"type"` instead of legacy `"condition"`).
- Normalizes all 3,588 recipe advancements to MC 26.4.1 schema (`"recipes": [...]`
  plural on `minecraft:recipe_unlocked`).
- Splits recipes & advancements cleanly:
  - 1,714 vanilla/self recipes + 1,714 advancements emitted in static `mod/data/`
    (zero `neoforge:conditions`, zero foreign item refs, flat string ingredients).
  - 1,874 cross-mod recipes + 1,874 advancements (105 `(modid, family)` entries across
    16 parent mods, including the 2 `mekanism` `antimatter_block` recipes) emitted inline
    into `mod/src/optional_data.rs`, gated at runtime via `Hooks::data_pack_files` on
    `host.mods()`.
  - 16 `powah:energizing` recipes skipped (custom Powah recipe type not in Horizon).
- Emits `data/allthecompressed/horizon/creative_tab/allthecompressed.json` and bundles
  `mod/NOTICE` inside the `.hmod`.
"""
from __future__ import annotations

import hashlib
import json
import shutil
import struct
import sys
import zipfile
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/allthecompressed-1.21.1-4.4.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MOD_ID = "allthecompressed"

# Exact furnace fuel burn times from `data/neoforge/data_maps/item/furnace_fuels.json`.
# All values fit in signed i32 (max 1,417,176,000 <= 2,147,483,647).
FURNACE_FUELS: dict[str, int] = {
    "blaze_rod_block": 24_000,
    "blaze_rod_block_1x": 216_000,
    "blaze_rod_block_2x": 1_944_000,
    "blaze_rod_block_3x": 17_496_000,
    "blaze_rod_block_4x": 157_464_000,
    "blaze_rod_block_5x": 1_417_176_000,
    "coal_block_1x": 144_000,
    "coal_block_2x": 1_296_000,
    "coal_block_3x": 11_664_000,
    "coal_block_4x": 104_976_000,
    "coal_block_5x": 944_784_000,
}

# Exact vanilla MapColor ids used by ModRegistry.java / OverlayEntry.java.
MAP_COLOR_GRASS = 1
MAP_COLOR_SAND = 2
MAP_COLOR_METAL = 6
MAP_COLOR_STONE = 11
MAP_COLOR_COLOR_ORANGE = 15
MAP_COLOR_COLOR_YELLOW = 18
MAP_COLOR_COLOR_PURPLE = 24
MAP_COLOR_GOLD = 30
MAP_COLOR_PODZOL = 34

BASE_BLOCK_DECLS: dict[str, dict] = {
    "flint_block": {
        "template": "minecraft:stone",
        "properties": {"map_color": MAP_COLOR_STONE, "sounds": "minecraft:stone"},
    },
    "blaze_rod_block": {
        "template": "minecraft:stone",
        "properties": {"map_color": MAP_COLOR_GOLD, "sounds": "minecraft:stone"},
    },
    "antimatter_block": {
        "template": "minecraft:stone",
        "properties": {"map_color": MAP_COLOR_COLOR_PURPLE, "sounds": "minecraft:stone"},
    },
}

SPECIAL_VANILLA_DECLS: dict[str, dict] = {
    "minecraft:acacia_log": {
        "template": "minecraft:acacia_planks",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:acacia_log", "ignited_by_lava": True},
    },
    "minecraft:birch_log": {
        "template": "minecraft:birch_planks",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:birch_log", "ignited_by_lava": True},
    },
    "minecraft:cherry_log": {
        "template": "minecraft:cherry_planks",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:cherry_log", "ignited_by_lava": True},
    },
    "minecraft:dark_oak_log": {
        "template": "minecraft:dark_oak_planks",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:dark_oak_log", "ignited_by_lava": True},
    },
    "minecraft:jungle_log": {
        "template": "minecraft:jungle_planks",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:jungle_log", "ignited_by_lava": True},
    },
    "minecraft:mangrove_log": {
        "template": "minecraft:mangrove_planks",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:mangrove_log", "ignited_by_lava": True},
    },
    "minecraft:oak_log": {
        "template": "minecraft:oak_planks",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:oak_log", "ignited_by_lava": True},
    },
    "minecraft:spruce_log": {
        "template": "minecraft:spruce_planks",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:spruce_log", "ignited_by_lava": True},
    },
    "minecraft:basalt": {
        "template": "minecraft:stone",
        "properties": {"hardness": 1.25, "explosion_resistance": 4.2, "sounds": "minecraft:basalt", "requires_tool": True},
    },
    "minecraft:bone_block": {
        "template": "minecraft:stone",
        "properties": {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:bone_block", "map_color": MAP_COLOR_SAND, "requires_tool": True},
    },
    "minecraft:deepslate": {
        "template": "minecraft:cobbled_deepslate",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:deepslate", "requires_tool": True},
    },
    "minecraft:hay_block": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:hay_block", "map_color": MAP_COLOR_COLOR_YELLOW, "ignited_by_lava": True},
    },
    "minecraft:sand": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:sand", "map_color": MAP_COLOR_SAND},
    },
    "minecraft:red_sand": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:red_sand", "map_color": MAP_COLOR_COLOR_ORANGE},
    },
    "minecraft:gravel": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.6, "explosion_resistance": 0.6, "sounds": "minecraft:gravel", "map_color": MAP_COLOR_STONE},
    },
    "minecraft:grass_block": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.6, "explosion_resistance": 0.6, "sounds": "minecraft:grass_block", "map_color": MAP_COLOR_GRASS},
    },
    "minecraft:mycelium": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.6, "explosion_resistance": 0.6, "sounds": "minecraft:mycelium", "map_color": MAP_COLOR_COLOR_PURPLE},
    },
    "minecraft:podzol": {
        "template": "minecraft:dirt",
        "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:podzol", "map_color": MAP_COLOR_PODZOL},
    },
    "minecraft:copper_block": {
        "template": "minecraft:waxed_copper_block",
    },
}

MODDED_FALLBACK_DECL: dict = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 1.0,
        "explosion_resistance": 1.0,
        "map_color": MAP_COLOR_METAL,
        "sounds": "minecraft:stone",
    },
}

# Clean original procedural palette + style for each modded-parent fallback texture.
# Tuple: (style, (r, g, b))
COMPAT_TEX_SPEC: dict[str, tuple[str, tuple[int, int, int]]] = {
    # Allthemodium
    "allthemodium_block": ("metal", (245, 194, 66)),
    "vibranium_block": ("metal", (54, 214, 152)),
    "unobtainium_block": ("metal", (181, 66, 232)),
    "vibranium_allthemodium_alloy_block": ("metal", (166, 219, 102)),
    "unobtainium_allthemodium_alloy_block": ("metal", (224, 128, 154)),
    "unobtainium_vibranium_alloy_block": ("metal", (122, 130, 224)),
    "raw_allthemodium_block": ("raw_ore", (232, 174, 52)),
    "raw_vibranium_block": ("raw_ore", (46, 192, 138)),
    "raw_unobtainium_block": ("raw_ore", (162, 58, 212)),
    "ancient_stone": ("stone", (112, 106, 98)),
    "ancient_log_0": ("log_side", (98, 76, 58)),
    "ancient_log_0_top": ("log_top", (134, 104, 78)),
    "piglich_heart_block": ("gem", (158, 42, 120)),
    # AllTheOres metals/alloys
    "aluminum_block": ("metal", (202, 209, 214)),
    "brass_block": ("metal", (214, 175, 76)),
    "bronze_block": ("metal", (196, 132, 72)),
    "constantan_block": ("metal", (189, 146, 108)),
    "electrum_block": ("metal", (232, 210, 104)),
    "enderium_block": ("metal", (38, 146, 148)),
    "invar_block": ("metal", (164, 171, 166)),
    "iridium_block": ("metal", (208, 212, 226)),
    "lead_block": ("metal", (84, 92, 114)),
    "lumium_block": ("metal", (245, 222, 128)),
    "nickel_block": ("metal", (192, 190, 168)),
    "osmium_block": ("metal", (142, 170, 194)),
    "platinum_block": ("metal", (174, 206, 224)),
    "signalum_block": ("metal", (222, 86, 48)),
    "silver_block": ("metal", (214, 224, 232)),
    "steel_block": ("metal", (118, 124, 130)),
    "tin_block": ("metal", (178, 194, 198)),
    "uranium_block": ("metal", (122, 196, 86)),
    "zinc_block": ("metal", (186, 194, 184)),
    # AllTheOres gems/minerals
    "cinnabar_block": ("gem", (196, 56, 48)),
    "fluorite_block": ("gem", (124, 206, 214)),
    "peridot_block": ("gem", (128, 208, 72)),
    "ruby_block": ("gem", (196, 36, 58)),
    "salt_block": ("soil", (232, 228, 224)),
    "sapphire_block": ("gem", (44, 102, 212)),
    "sulfur_block": ("soil", (224, 206, 68)),
    # AllTheOres raw ores
    "raw_aluminum_block": ("raw_ore", (184, 192, 198)),
    "raw_iridium_block": ("raw_ore", (190, 196, 214)),
    "raw_lead_block": ("raw_ore", (78, 86, 106)),
    "raw_nickel_block": ("raw_ore", (176, 172, 148)),
    "raw_osmium_block": ("raw_ore", (128, 158, 184)),
    "raw_platinum_block": ("raw_ore", (158, 192, 212)),
    "raw_silver_block": ("raw_ore", (196, 208, 218)),
    "raw_tin_block": ("raw_ore", (164, 180, 186)),
    "raw_uranium_block": ("raw_ore", (108, 176, 74)),
    "raw_zinc_block": ("raw_ore", (168, 176, 166)),
    # AllTheTweaks
    "atm_star_block": ("gem", (245, 202, 92)),
    "ender_pearl_block": ("gem", (28, 134, 124)),
    "greg_star_block": ("gem", (226, 232, 240)),
    "nether_star_block": ("gem", (234, 246, 250)),
    # AoA3
    "ancient_rock": ("stone", (96, 92, 86)),
    "baobab_log": ("log_side", (118, 92, 68)),
    "baobab_log_top": ("log_top", (158, 128, 96)),
    "baobab_planks": ("planks", (162, 130, 94)),
    "emberstone_block": ("gem", (228, 96, 36)),
    "jade_block": ("gem", (56, 186, 108)),
    "limonite_block": ("metal", (204, 142, 62)),
    "precasian_cobblestone": ("cobble", (118, 124, 108)),
    "precasian_soil": ("soil", (104, 84, 62)),
    "precasian_stone": ("stone", (124, 130, 114)),
    "raw_emberstone_block": ("raw_ore", (204, 80, 32)),
    "raw_limonite_block": ("raw_ore", (184, 126, 54)),
    "skeletal_ingot_block": ("metal", (222, 214, 194)),
    "stranglewood_log": ("log_side", (74, 88, 72)),
    "stranglewood_log_top": ("log_top", (112, 126, 102)),
    "stranglewood_planks": ("planks", (106, 118, 96)),
    # AE2 / ExtendedAE / AppFlux / MEGA Cells
    "certus_quartz_block": ("gem", (188, 224, 244)),
    "fluix_block": ("gem", (134, 88, 196)),
    "sky_stone_block": ("stone", (46, 52, 58)),
    "entro_block": ("gem", (66, 206, 184)),
    "silicon_block": ("metal", (94, 98, 114)),
    "charged_redstone_block": ("gem", (222, 56, 52)),
    "sky_bronze_block": ("metal", (166, 116, 86)),
    "sky_osmium_block": ("metal", (114, 146, 168)),
    "sky_steel_block": ("metal", (96, 106, 116)),
    # Ender IO
    "conductive_alloy_block": ("metal", (196, 128, 118)),
    "copper_alloy_block": ("metal", (208, 122, 74)),
    "dark_steel_block": ("metal", (68, 72, 78)),
    "end_steel_block": ("metal", (184, 182, 134)),
    "energetic_alloy_block": ("metal", (226, 162, 62)),
    "pulsating_alloy_block": ("metal", (78, 196, 116)),
    "redstone_alloy_block": ("metal", (176, 48, 48)),
    "soularium_block": ("metal", (102, 82, 64)),
    "vibrant_alloy_block": ("metal", (162, 224, 72)),
    # Ex Deorum
    "crushed_blackstone": ("crushed", (58, 52, 56)),
    "crushed_deepslate": ("crushed", (86, 88, 94)),
    "crushed_end_stone": ("crushed", (214, 212, 162)),
    "crushed_netherrack": ("crushed", (118, 52, 52)),
    "dust": ("soil", (218, 210, 178)),
    # Forbidden & Arcanus / PneumaticCraft / Productive Bees
    "darkstone": ("stone", (62, 60, 68)),
    "compressed_iron_block": ("metal", (102, 106, 112)),
    "wax_block": ("soil", (228, 198, 116)),
    # Powah
    "blazing_crystal_block": ("gem", (238, 152, 42)),
    "energized_steel_block": ("metal", (198, 194, 172)),
    "niotic_crystal_block": ("gem", (62, 206, 232)),
    "nitro_crystal_block": ("gem", (206, 54, 54)),
    "spirited_crystal_block": ("gem", (128, 224, 86)),
    "uraninite_block": ("gem", (86, 204, 102)),
    # XyCraft
    "kivi": ("stone", (78, 84, 92)),
    "xychorium_storage_blue": ("xychorium", (17, 100, 255)),
    "xychorium_storage_dark": ("xychorium", (46, 50, 58)),
    "xychorium_storage_green": ("xychorium", (34, 206, 78)),
    "xychorium_storage_light": ("xychorium", (232, 240, 250)),
    "xychorium_storage_red": ("xychorium", (228, 42, 48)),
    "cloudfx": ("cloudfx", (255, 255, 255)),
}


def clamp_byte(v: float) -> int:
    return max(0, min(255, int(round(v))))


def pixel_noise(seed: str, x: int, y: int) -> float:
    h = hashlib.blake2b(f"{seed}:{x}:{y}".encode("utf-8"), digest_size=2).digest()
    return (int.from_bytes(h, "big") / 65535.0) * 2.0 - 1.0


def scale_rgb(base: tuple[int, int, int], factor: float, delta: float = 0.0) -> tuple[int, int, int, int]:
    return (
        clamp_byte(base[0] * factor + delta),
        clamp_byte(base[1] * factor + delta),
        clamp_byte(base[2] * factor + delta),
        255,
    )


def encode_png_rgba(width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> bytes:
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def render_compat_texture(name: str, style: str, base: tuple[int, int, int]) -> bytes:
    w = h = 16
    px: list[tuple[int, int, int, int]] = []
    for y in range(h):
        for x in range(w):
            n = pixel_noise(name, x, y)
            edge = x == 0 or y == 0 or x == 15 or y == 15
            inner_edge = x == 1 or y == 1 or x == 14 or y == 14
            if style == "metal":
                sheen = 0.09 if ((x + y) in (6, 7, 15, 16)) else 0.0
                if edge:
                    f = 0.62 if (x == 15 or y == 15) else 0.88
                elif inner_edge:
                    f = 1.18 if (x == 1 or y == 1) else 0.80
                else:
                    f = 0.96 + sheen + 0.06 * n
                px.append(scale_rgb(base, f))
            elif style == "raw_ore":
                blob = ((x % 5) - 2) ** 2 + ((y % 5) - 2) ** 2
                if edge:
                    f = 0.68 + 0.1 * n
                elif blob <= 2:
                    f = 1.16 + 0.1 * n
                elif blob <= 5:
                    f = 0.94 + 0.1 * n
                else:
                    f = 0.60 + 0.08 * n
                px.append(scale_rgb(base, f))
            elif style == "gem":
                d1 = abs((x - 7.5) + (y - 7.5))
                d2 = abs((x - 7.5) - (y - 7.5))
                sparkle = (x, y) in ((3, 3), (4, 3), (3, 4), (11, 5), (5, 11))
                if edge:
                    f = 0.66
                elif sparkle:
                    px.append(scale_rgb(base, 1.25, 48))
                    continue
                elif d1 < 3.5 and d2 < 3.5:
                    f = 1.16 + 0.06 * n
                elif d1 < 6.0 or d2 < 6.0:
                    f = 0.96 + 0.08 * n
                else:
                    f = 0.78 + 0.08 * n
                px.append(scale_rgb(base, f))
            elif style == "cobble":
                cell_x = (x + (2 if y % 8 >= 4 else 0)) % 6
                cell_y = y % 4
                seam = cell_x == 0 or cell_y == 0
                f = (0.58 if seam else 0.96) + 0.12 * n
                px.append(scale_rgb(base, f))
            elif style == "crushed":
                f = 0.88 + 0.24 * n
                px.append(scale_rgb(base, f))
            elif style == "soil":
                f = 0.94 + 0.12 * n
                px.append(scale_rgb(base, f))
            elif style == "log_side":
                stripe = ((x % 3 == 0) * -0.14) + ((x % 4 == 1) * 0.07)
                f = 0.96 + stripe + 0.08 * n
                px.append(scale_rgb(base, f))
            elif style == "log_top":
                dist = max(abs(x - 7.5), abs(y - 7.5))
                if dist >= 6.5:
                    f = 0.56 + 0.06 * n
                elif int(dist) % 2 == 0:
                    f = 1.10 + 0.05 * n
                else:
                    f = 0.86 + 0.05 * n
                px.append(scale_rgb(base, f))
            elif style == "planks":
                seam_h = y in (0, 4, 8, 12)
                seam_v = (y < 4 and x == 9) or (4 <= y < 8 and x == 3) or (8 <= y < 12 and x == 12) or (y >= 12 and x == 6)
                grain = 0.05 * pixel_noise(f"{name}:g", x // 3, y)
                f = (0.64 if (seam_h or seam_v) else 0.98) + grain + 0.04 * n
                px.append(scale_rgb(base, f))
            elif style == "xychorium":
                dist = abs(x - 7.5) + abs(y - 7.5)
                if edge:
                    f = 0.45
                elif inner_edge:
                    f = 1.15
                elif dist < 5.5:
                    f = 1.18 + 0.06 * n
                else:
                    f = 0.82 + 0.08 * n
                px.append(scale_rgb(base, f))
            elif style == "cloudfx":
                dist = abs(x - 7.5) + abs(y - 7.5)
                alpha = 90 if dist < 4.5 else (42 if dist < 7.5 else 0)
                if alpha == 0:
                    px.append((0, 0, 0, 0))
                else:
                    px.append((255, 255, 255, alpha))
            else:  # stone
                band = 0.04 * pixel_noise(f"{name}:b", x // 2, y // 2)
                f = 0.94 + band + 0.09 * n
                px.append(scale_rgb(base, f))
    return encode_png_rgba(w, h, px)


def compat_name_for_texture(tex_ref: str, block_stem: str) -> str:
    """Map a foreign texture reference to a deterministic `compat/<name>` stem."""
    ns, path = tex_ref.split(":", 1)
    leaf = path.rsplit("/", 1)[-1]
    if ns == "xycraft_world" and leaf == "xychorium_storage_single":
        family, _ = parse_family_and_tier(block_stem)
        return family
    if ns == "ae2" and leaf == "quartz_block":
        return "certus_quartz_block"
    if ns == "productivebees" and leaf == "wax":
        return "wax_block"
    return leaf


def strip_neoforge_data(node: object) -> object:
    if isinstance(node, dict):
        return {k: strip_neoforge_data(v) for k, v in node.items() if k != "neoforge_data"}
    if isinstance(node, list):
        return [strip_neoforge_data(v) for v in node]
    return node


def rewrite_model_foreign_textures(model: dict, block_stem: str, generated_compat: set[str]) -> bool:
    """Rewrite any non-minecraft / non-allthecompressed texture refs to compat PNGs."""
    textures = model.get("textures")
    if not isinstance(textures, dict):
        return False
    changed = False
    primary_compat: str | None = None
    for key, val in list(textures.items()):
        if not isinstance(val, str) or val.startswith("#"):
            continue
        ns = val.split(":", 1)[0] if ":" in val else "minecraft"
        if ns in ("minecraft", MOD_ID):
            continue
        cname = compat_name_for_texture(val, block_stem)
        if cname not in COMPAT_TEX_SPEC:
            raise KeyError(f"Missing COMPAT_TEX_SPEC entry for {cname!r} (from {val!r} in {block_stem})")
        textures[key] = f"{MOD_ID}:block/compat/{cname}"
        generated_compat.add(cname)
        if primary_compat is None and cname != "cloudfx":
            primary_compat = cname
        changed = True
    if changed and primary_compat is not None:
        textures["particle"] = f"{MOD_ID}:block/compat/{primary_compat}"
        model["elements"] = strip_neoforge_data(model.get("elements", []))
    return changed


def convert_ingredient_26(val: object) -> object:
    if isinstance(val, str):
        return val
    if isinstance(val, dict):
        if "item" in val and isinstance(val["item"], str):
            return val["item"]
        if "tag" in val and isinstance(val["tag"], str):
            return f"#{val['tag']}"
    if isinstance(val, list):
        return [convert_ingredient_26(x) for x in val]
    return val


def filter_self_conditions(obj: dict) -> dict:
    conds = obj.get("neoforge:conditions")
    if not isinstance(conds, list):
        return obj
    kept = [
        c
        for c in conds
        if not (
            isinstance(c, dict)
            and c.get("type") in ("neoforge:mod_loaded", "forge:mod_loaded")
            and c.get("modid") == MOD_ID
        )
    ]
    out = dict(obj)
    if kept:
        out["neoforge:conditions"] = kept
    else:
        out.pop("neoforge:conditions", None)
    return out


def normalize_loot_condition_26(cond: object) -> object:
    if isinstance(cond, list):
        return [normalize_loot_condition_26(c) for c in cond]
    if isinstance(cond, dict):
        out = {}
        for k, v in cond.items():
            if k == "condition" and "type" not in cond:
                out["type"] = v
            elif k in ("terms", "term", "conditions"):
                out[k] = normalize_loot_condition_26(v)
            else:
                out[k] = v
        return out
    return cond


def normalize_loot_table_26(table: dict) -> dict:
    """Apply MC 26.4.1 loot table schema fixes on top of `cc.convert_loot_table`."""
    out = cc.convert_loot_table(table)
    pools = out.get("pools")
    if isinstance(pools, list):
        for pool in pools:
            if not isinstance(pool, dict):
                continue
            r = pool.get("rolls")
            if isinstance(r, float) and r.is_integer():
                pool["rolls"] = int(r)
            if pool.get("bonus_rolls") in (0, 0.0):
                pool.pop("bonus_rolls", None)
            if "conditions" in pool:
                norm_conds = normalize_loot_condition_26(pool.pop("conditions"))
                if isinstance(norm_conds, list) and len(norm_conds) == 1:
                    pool["condition"] = norm_conds[0]
                elif isinstance(norm_conds, list) and norm_conds:
                    pool["condition"] = {"type": "minecraft:all_of", "terms": norm_conds}
                elif isinstance(norm_conds, dict):
                    pool["condition"] = norm_conds
            entries = pool.get("entries")
            if isinstance(entries, list):
                for entry in entries:
                    if not isinstance(entry, dict):
                        continue
                    if "conditions" in entry:
                        entry["conditions"] = normalize_loot_condition_26(entry["conditions"])
                    if "children" in entry:
                        entry["children"] = normalize_loot_condition_26(entry["children"])
    return out


def normalize_advancement_26(adv: dict) -> dict:
    """Convert `minecraft:recipe_unlocked` singular `recipe` to MC 26.4.1 plural `recipes`."""
    out = json.loads(json.dumps(adv))
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        for crit in criteria.values():
            if not isinstance(crit, dict):
                continue
            if crit.get("trigger") == "minecraft:recipe_unlocked":
                conds = crit.get("conditions")
                if isinstance(conds, dict) and "recipe" in conds and "recipes" not in conds:
                    rec = conds.pop("recipe")
                    conds["recipes"] = [rec] if isinstance(rec, str) else rec
    return out


def make_block_decl(block_name: str, parent_id: str | None) -> dict:
    if block_name in BASE_BLOCK_DECLS:
        base = BASE_BLOCK_DECLS[block_name]
    elif parent_id is None:
        base = MODDED_FALLBACK_DECL
    elif parent_id.startswith(f"{MOD_ID}:"):
        self_base = parent_id.split(":", 1)[1]
        base = BASE_BLOCK_DECLS.get(self_base, MODDED_FALLBACK_DECL)
    elif parent_id in SPECIAL_VANILLA_DECLS:
        base = SPECIAL_VANILLA_DECLS[parent_id]
    elif parent_id.startswith("minecraft:"):
        base = {"template": parent_id}
    else:
        base = MODDED_FALLBACK_DECL

    decl = json.loads(json.dumps(base))
    if block_name in FURNACE_FUELS:
        decl.setdefault("components", {})["minecraft:cooking_fuel"] = {
            "burn_time": FURNACE_FUELS[block_name],
            "speed_multiplier": 1.0,
        }
    return decl


def parse_family_and_tier(name: str) -> tuple[str, int]:
    if len(name) >= 3 and name[-3] == "_" and name[-2].isdigit() and name[-1] == "x":
        tier = int(name[-2])
        if 1 <= tier <= 9:
            return name[:-3], tier
    return name, 0


def clean_generated_dirs() -> None:
    for rel in (
        f"assets/{MOD_ID}",
        "assets/minecraft",
        f"data/{MOD_ID}",
        "data/minecraft",
    ):
        target = MOD_DIR / rel
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def write_attribution() -> None:
    copied = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    notice_text = (
        "AllTheCompressed Horizon Port\n"
        "Original mod: AllTheCompressed (allthecompressed) 4.4.0 for NeoForge 1.21.1\n"
        "Authors: Pdiddy973\n"
        "License: MIT (declared in META-INF/neoforge.mods.toml; no standalone LICENSE file in jar)\n"
        "Source jar: allthecompressed-1.21.1-4.4.0.jar\n"
        "Asset policy: PERMISSIVE_EXTRACT\n"
        "Notes: 104 modded-parent families (936 blocks) use original procedural fallback base\n"
        "textures under assets/allthecompressed/textures/block/compat/ beneath upstream layer_1..9\n"
        "overlays so zero external/ARR textures are redistributed and zero missing-texture cubes render.\n"
    )
    (PORT_DIR / "NOTICE").write_text(notice_text, encoding="utf-8")
    (MOD_DIR / "NOTICE").write_text(notice_text, encoding="utf-8")
    if not copied:
        (PORT_DIR / "UPSTREAM-ATTRIBUTION.md").write_text(
            "# Upstream Attribution — AllTheCompressed\n\n"
            "- **Mod:** AllTheCompressed (`allthecompressed`) 4.4.0 for NeoForge 1.21.1\n"
            "- **Author:** Pdiddy973\n"
            "- **License:** MIT (declared in `META-INF/neoforge.mods.toml`; no standalone LICENSE file in jar)\n"
            "- **Source jar:** `allthecompressed-1.21.1-4.4.0.jar`\n"
            "- **Extracted assets:** `assets/allthecompressed/` (blockstates, models, textures, lang)\n"
            "- **Procedural compat base textures:** `assets/allthecompressed/textures/block/compat/` (108 PNGs)\n"
            "- **Converted data:** `data/allthecompressed/` and `data/minecraft/tags/block/`\n",
            encoding="utf-8",
        )


def write_block_atlas() -> None:
    tex_root = MOD_DIR / "assets" / MOD_ID / "textures"
    sources = []
    for png in sorted(tex_root.rglob("*.png")):
        rel = png.relative_to(tex_root).with_suffix("").as_posix()
        sources.append({"type": "minecraft:single", "resource": f"{MOD_ID}:{rel}"})
    cc.write_json(MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json", {"sources": sources})


def write_optional_data_rs(gated_entries: list[tuple[str, str, str, bool]]) -> None:
    """Emit compact inline `mod/src/optional_data.rs` (zero `include_bytes!`).

    Each entry is `(modid, family, parent_item, is_tiered)`:
    - `is_tiered == True`: emits tiers `1x..=9x` compress & decompress recipes + advancements.
    - `is_tiered == False`: emits base block compress & decompress recipe + advancement.
    """
    lines = [
        "//! Cross-mod gated recipes and advancements for AllTheCompressed.",
        "//!",
        "//! Generated by `tools/build_content.py`. Every entry below is withheld from static",
        "//! `mod/data/` and injected via `Hooks::data_pack_files` only when its parent mod",
        "//! namespace is reported by `ctx.mods()` during `register`. All JSON is generated inline.",
        "",
        "/// One gated compression entry: `(required_modid, family_stem, parent_item_id, tiered_1x_to_9x)`.",
        "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
        "pub struct GatedEntry {",
        "    pub modid: &'static str,",
        "    pub family: &'static str,",
        "    pub parent_item: &'static str,",
        "    pub tiered: bool,",
        "}",
        "",
        "/// All 105 cross-mod gated entries (104 modded-parent 1x..9x families + `mekanism` `antimatter_block`).",
        "/// Together they gate 1,874 recipes and 1,874 matching MC 26.4.1 advancements.",
        f"pub const GATED_ENTRIES: &[GatedEntry] = &[",
    ]
    for modid, family, parent_item, tiered in sorted(gated_entries, key=lambda t: (t[0], t[1], t[3])):
        t_str = "true" if tiered else "false"
        lines.append(
            f'    GatedEntry {{ modid: "{modid}", family: "{family}", parent_item: "{parent_item}", tiered: {t_str} }},'
        )
    lines.extend(
        [
            "];",
            "",
            "fn shaped_compress_json(ingredient: &str, result_id: &str) -> String {",
            '    format!(',
            '        "{{\\"type\\":\\"minecraft:crafting_shaped\\",\\"category\\":\\"building\\",\\"key\\":{{\\"#\\":\\"{ingredient}\\"}},\\"pattern\\":[\\"###\\",\\"###\\",\\"###\\"],\\"result\\":{{\\"count\\":1,\\"id\\":\\"{result_id}\\"}}}}"',
            "    )",
            "}",
            "",
            "fn shapeless_decompress_json(ingredient: &str, result_id: &str) -> String {",
            '    format!(',
            '        "{{\\"type\\":\\"minecraft:crafting_shapeless\\",\\"category\\":\\"building\\",\\"ingredients\\":[\\"{ingredient}\\"],\\"result\\":{{\\"count\\":9,\\"id\\":\\"{result_id}\\"}}}}"',
            "    )",
            "}",
            "",
            "fn recipe_advancement_json(recipe_id: &str, trigger_item: &str) -> String {",
            "    let item_path = trigger_item.split_once(':').map_or(trigger_item, |(_, p)| p);",
            '    format!(',
            '        "{{\\"parent\\":\\"minecraft:recipes/root\\",\\"criteria\\":{{\\"has_{item_path}\\":{{\\"conditions\\":{{\\"items\\":[{{\\"items\\":\\"{trigger_item}\\"}}]}},\\"trigger\\":\\"minecraft:inventory_changed\\"}},\\"has_the_recipe\\":{{\\"conditions\\":{{\\"recipes\\":[\\"{recipe_id}\\"]}},\\"trigger\\":\\"minecraft:recipe_unlocked\\"}}}},\\"requirements\\":[[\\"has_the_recipe\\",\\"has_{item_path}\\"]],\\"rewards\\":{{\\"recipes\\":[\\"{recipe_id}\\"]}}}}"',
            "    )",
            "}",
            "",
            "fn push_pair(out: &mut Vec<(String, Vec<u8>)>, stem: &str, parent_item: &str) {",
            '    let block_id = format!("allthecompressed:{stem}");',
            '    let comp_id = format!("allthecompressed:compress/{stem}");',
            '    let decomp_id = format!("allthecompressed:decompress/{stem}");',
            "",
            "    out.push((",
            '        format!("data/allthecompressed/recipe/compress/{stem}.json"),',
            "        shaped_compress_json(parent_item, &block_id).into_bytes(),",
            "    ));",
            "    out.push((",
            '        format!("data/allthecompressed/recipe/decompress/{stem}.json"),',
            "        shapeless_decompress_json(&block_id, parent_item).into_bytes(),",
            "    ));",
            "    out.push((",
            '        format!("data/allthecompressed/advancement/recipes/building_blocks/compress/{stem}.json"),',
            "        recipe_advancement_json(&comp_id, parent_item).into_bytes(),",
            "    ));",
            "    out.push((",
            '        format!("data/allthecompressed/advancement/recipes/building_blocks/decompress/{stem}.json"),',
            "        recipe_advancement_json(&decomp_id, &block_id).into_bytes(),",
            "    ));",
            "}",
            "",
            "/// Build all gated recipe and advancement files whose required parent mod satisfies `is_loaded`.",
            "pub fn collect_for_mods<F>(mut is_loaded: F) -> Vec<(String, Vec<u8>)>",
            "where",
            "    F: FnMut(&str) -> bool,",
            "{",
            "    let mut out = Vec::new();",
            "    for entry in GATED_ENTRIES {",
            "        if !is_loaded(entry.modid) {",
            "            continue;",
            "        }",
            "        if entry.tiered {",
            "            for tier in 1u8..=9 {",
            '                let stem = format!("{}_{tier}x", entry.family);',
            "                let parent = if tier == 1 {",
            "                    entry.parent_item.to_owned()",
            "                } else {",
            '                    format!("allthecompressed:{}_{}x", entry.family, tier - 1)',
            "                };",
            "                push_pair(&mut out, &stem, &parent);",
            "            }",
            "        } else {",
            "            push_pair(&mut out, entry.family, entry.parent_item);",
            "        }",
            "    }",
            "    out",
            "}",
            "",
        ]
    )
    (MOD_DIR / "src" / "optional_data.rs").write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    clean_generated_dirs()
    write_attribution()

    stats = {
        "assets": 0,
        "compat_textures": 0,
        "models_rewritten": 0,
        "item_defs": 0,
        "blocks": 0,
        "recipes_active": 0,
        "recipes_gated": 0,
        "recipes_skipped_powah": 0,
        "loot_tables": 0,
        "tags": 0,
        "advancements_active": 0,
        "advancements_gated": 0,
        "gated_entries": 0,
    }

    family_parents: dict[str, str] = {}
    all_block_names: list[str] = []
    generated_compat: set[str] = set()
    gated_entries_map: dict[tuple[str, str, bool], str] = {}

    with zipfile.ZipFile(JAR_PATH) as z:
        names = sorted(z.namelist())

        # 1. Extract all mod assets (blockstates, models, textures, lang), rewriting
        #    foreign texture references in block models to policy-safe compat PNGs.
        for name in names:
            if name.startswith(f"assets/{MOD_ID}/") and not name.endswith("/"):
                raw = z.read(name)
                if name.startswith(f"assets/{MOD_ID}/models/block/") and name.endswith(".json"):
                    model = json.loads(raw.decode("utf-8"))
                    if rewrite_model_foreign_textures(model, Path(name).stem, generated_compat):
                        stats["models_rewritten"] += 1
                    cc.write_json(MOD_DIR / name, model)
                else:
                    dest = MOD_DIR / name
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    dest.write_bytes(raw)
                stats["assets"] += 1
                if name.startswith(f"assets/{MOD_ID}/blockstates/") and name.endswith(".json"):
                    all_block_names.append(Path(name).stem)

        # 1b. Emit procedural 16x16 RGBA compat fallback textures.
        compat_dir = MOD_DIR / "assets" / MOD_ID / "textures" / "block" / "compat"
        compat_dir.mkdir(parents=True, exist_ok=True)
        for cname in sorted(generated_compat):
            style, rgb = COMPAT_TEX_SPEC[cname]
            (compat_dir / f"{cname}.png").write_bytes(render_compat_texture(cname, style, rgb))
            stats["compat_textures"] += 1

        # 2. Discover exact parent block id for every compressed family from `_1x` recipes.
        for name in names:
            if name.startswith(f"data/{MOD_ID}/recipe/compress/") and name.endswith("_1x.json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                parent_id = obj.get("key", {}).get("#", {}).get("item")
                if isinstance(parent_id, str):
                    family = Path(name).stem[:-3]
                    family_parents[family] = parent_id

        # 3. Emit Horizon 26.4.1 item definitions and block declarations.
        for bname in sorted(all_block_names):
            cc.write_item_definition(MOD_DIR, MOD_ID, bname, f"{MOD_ID}:block/{bname}")
            stats["item_defs"] += 1
            family, tier = parse_family_and_tier(bname)
            parent_id = None if tier == 0 else family_parents.get(family)
            decl = make_block_decl(bname, parent_id)
            cc.write_json(MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{bname}.json", decl)
            stats["blocks"] += 1

        # 4. Convert recipes, loot tables, tags, and advancements.
        for name in names:
            if name.endswith("/") or not name.startswith("data/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns not in (MOD_ID, "minecraft"):
                continue
            if ns == "minecraft" and folder != "tags":
                continue

            if folder == "recipe" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                rtype = obj.get("type", "")
                if rtype == "powah:energizing":
                    stats["recipes_skipped_powah"] += 1
                    continue
                obj = filter_self_conditions(obj)
                conds = obj.get("neoforge:conditions")
                if conds:
                    # Cross-mod gated recipe -> inline optional_data.rs
                    modid = conds[0]["modid"]
                    stem = Path(name).stem
                    fam, tier = parse_family_and_tier(stem)
                    is_tiered = tier > 0
                    if name.startswith(f"data/{MOD_ID}/recipe/compress/"):
                        if (not is_tiered) or tier == 1:
                            parent_item = convert_ingredient_26(obj["key"]["#"])
                            assert isinstance(parent_item, str)
                            gated_entries_map[(modid, fam, is_tiered)] = parent_item
                    stats["recipes_gated"] += 1
                    continue
                if rtype == "minecraft:crafting_shaped" and isinstance(obj.get("key"), dict):
                    obj["key"] = {k: convert_ingredient_26(v) for k, v in obj["key"].items()}
                elif rtype == "minecraft:crafting_shapeless" and isinstance(obj.get("ingredients"), list):
                    obj["ingredients"] = [convert_ingredient_26(v) for v in obj["ingredients"]]
                cc.write_json(MOD_DIR / name, obj)
                stats["recipes_active"] += 1

            elif folder == "loot_table" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                obj = normalize_loot_table_26(obj)
                cc.write_json(MOD_DIR / name, obj)
                stats["loot_tables"] += 1

            elif folder == "tags" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                stats["tags"] += 1

            elif folder == "advancement" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                obj = filter_self_conditions(obj)
                if obj.get("neoforge:conditions"):
                    stats["advancements_gated"] += 1
                    continue
                obj = normalize_advancement_26(obj)
                cc.write_json(MOD_DIR / name, obj)
                stats["advancements_active"] += 1

    # 5. Emit inline optional_data.rs for all cross-mod gated entries.
    gated_entries = [
        (modid, fam, parent_item, is_tiered)
        for (modid, fam, is_tiered), parent_item in gated_entries_map.items()
    ]
    write_optional_data_rs(gated_entries)
    stats["gated_entries"] = len(gated_entries)

    # 6. Emit MC 26.4.1 block atlas listing all extracted + compat textures.
    write_block_atlas()

    # 7. Creative tab ordering: base blocks first, then families grouped by name and tier 1x..9x.
    def tab_sort_key(bname: str) -> tuple[int, str, int]:
        family, tier = parse_family_and_tier(bname)
        return (0 if tier == 0 else 1, family, tier)

    tab_items = [f"{MOD_ID}:{b}" for b in sorted(all_block_names, key=tab_sort_key)]
    cc.write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / f"{MOD_ID}.json",
        {
            "title": f"itemGroup.{MOD_ID}",
            "icon": f"{MOD_ID}:cobblestone_9x",
            "items": tab_items,
        },
    )

    print(f"[PERMISSIVE_EXTRACT] allthecompressed built: {stats}")


if __name__ == "__main__":
    main()
