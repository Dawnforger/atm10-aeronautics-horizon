#!/usr/bin/env python3
"""100% Clean-Room original 16x16 pixel-art & JSON asset generator for Chipped.

Synthesizes cohesive Minecraft-style decorative textures, blockstates, models,
MC 26.4.1 items/*.json, and lang/en_us.json strictly from `mod/src/catalog.rs`
using `scaffold/cleanroom_art.py` primitives.

NEVER opens, reads, traces, or copies any upstream `.jar` file.
"""
from __future__ import annotations

import json
import math
import re
import shutil
import sys
from pathlib import Path
from typing import Any

from PIL import Image, ImageDraw

SCAFFOLD_DIR = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
sys.path.insert(0, str(SCAFFOLD_DIR))
import cleanroom_art as ca  # noqa: E402

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_DIR = MOD_DIR / "assets" / "chipped"
CATALOG_RS = MOD_DIR / "src" / "catalog.rs"

# Extended clean-room material base RGB palette (merged on top of cleanroom_art.COLOR_PALETTE).
MATERIAL_COLORS: dict[str, tuple[int, int, int]] = {
    **ca.COLOR_PALETTE,
    # Stones & mineral bases
    "smooth_stone": (166, 166, 164),
    "mossy_cobblestone": (110, 122, 102),
    "mossy_stone_bricks": (112, 124, 104),
    "cobblestone": (122, 122, 122),
    "cobbled_deepslate": (76, 76, 82),
    "deepslate": (82, 82, 88),
    "stone": (136, 136, 138),
    "andesite": (138, 138, 140),
    "diorite": (200, 198, 198),
    "granite": (154, 106, 90),
    "calcite": (222, 224, 218),
    "tuff": (108, 110, 102),
    "gilded_blackstone": (78, 66, 62),
    "blackstone": (52, 48, 56),
    "basalt": (78, 78, 84),
    "crying_obsidian": (44, 28, 72),
    "obsidian": (26, 22, 38),
    "netherite": (68, 62, 66),
    "ancient_debris": (104, 72, 62),
    "red_nether_bricks": (74, 22, 26),
    "nether_bricks": (48, 26, 30),
    "netherrack": (102, 46, 46),
    "soul_sand": (84, 64, 52),
    "red_sandstone": (184, 96, 46),
    "sandstone": (214, 200, 152),
    "sand": (218, 206, 156),
    "gravel": (130, 126, 126),
    "dirt": (134, 96, 66),
    "clay": (162, 168, 180),
    "mud_bricks": (136, 102, 76),
    "packed_mud": (140, 106, 78),
    "mud": (62, 58, 62),
    "bricks": (152, 96, 78),
    "terracotta": (152, 92, 68),
    "quartz": (232, 228, 220),
    "purpur": (170, 126, 170),
    "dark_prismarine": (54, 92, 78),
    "prismarine": (98, 160, 154),
    "end_stone": (218, 222, 162),
    "bone": (222, 218, 198),
    "amethyst": (140, 98, 192),
    "lapis": (42, 78, 164),
    "redstone": (176, 36, 28),
    "coal": (34, 34, 36),
    "raw_copper": (162, 102, 72),
    "raw_gold": (214, 172, 64),
    "raw_iron": (188, 162, 134),
    "magma": (144, 64, 36),
    "glowstone": (218, 178, 92),
    "sea_lantern": (172, 206, 204),
    "shroomlight": (224, 146, 76),
    "ochre_froglight": (236, 216, 158),
    "pearlescent_froglight": (224, 198, 212),
    "verdant_froglight": (178, 224, 172),
    "blue_ice": (118, 168, 244),
    "packed_ice": (142, 182, 242),
    "ice": (158, 198, 244),
    "snow": (240, 244, 246),
    "sponge": (196, 192, 78),
    "moss": (88, 124, 48),
    "dried_kelp": (58, 72, 42),
    "hay": (174, 146, 48),
    "pumpkin": (208, 122, 34),
    "melon": (114, 148, 42),
    "brown_mushroom": (148, 112, 84),
    "red_mushroom": (184, 48, 44),
    "mushroom_stem": (204, 198, 186),
    "nether_wart": (118, 24, 26),
    "warped_wart": (22, 122, 116),
    "dripstone": (132, 108, 88),
    "pointed_dripstone": (132, 108, 88),
    "lodestone": (148, 150, 154),
    "bookshelf": (152, 118, 72),
    "cobweb": (224, 228, 232),
    "lily_pad": (56, 118, 52),
    "ladder": (154, 118, 72),
    "vine": (66, 118, 48),
    "iron_bars": (146, 152, 158),
    "glass": (196, 228, 240),
    # Stripped woods (slightly warmer & lighter than logs)
    "stripped_acacia": (174, 92, 58),
    "stripped_birch": (198, 180, 128),
    "stripped_cherry": (226, 168, 174),
    "stripped_crimson": (138, 58, 92),
    "stripped_dark_oak": (88, 62, 38),
    "stripped_jungle": (172, 124, 84),
    "stripped_mangrove": (124, 58, 52),
    "stripped_oak": (176, 140, 88),
    "stripped_spruce": (118, 88, 54),
    "stripped_warped": (58, 144, 138),
    "redstone_lamp": (182, 122, 62),
}

# Workbench color/accent definitions.
WORKBENCH_STYLES: dict[str, tuple[tuple[int, int, int], tuple[int, int, int]]] = {
    "alchemy_bench": ((124, 86, 56), (168, 82, 206)),
    "botanist_workbench": ((142, 106, 66), (86, 178, 74)),
    "carpenters_table": ((166, 124, 72), (192, 198, 204)),
    "glassblower": ((132, 134, 138), (92, 204, 232)),
    "loom_table": ((156, 114, 72), (218, 88, 108)),
    "mason_table": ((138, 138, 142), (212, 162, 74)),
    "tinkering_table": ((118, 92, 64), (222, 162, 48)),
}

# Pattern keyword rules: first match wins. Keep rich & distinct for Chipped palettes.
PATTERN_RULES: list[tuple[tuple[str, ...], str]] = [
    (("angry",), "angry"),
    (("creeper",), "creeper"),
    (("mini_tiles", "minimized"), "mini_tiles"),
    (("pillar_top",), "pillar_top"),
    (("arched", "arch"), "arched"),
    (("leaded",), "leaded"),
    (("pillar",), "pillar"),
    (("brick_bond", "bricky"), "bricks"),
    (("bricks", "brick"), "bricks"),
    (("tiles", "tiled", "tile"), "tiles"),
    (("mosaic",), "mosaic"),
    (("carved", "carving", "inscribed", "engraved", "etched"), "carved"),
    (("checkered",), "checkered"),
    (("cobbled", "cobble"), "cobbled"),
    (("basket_woven", "woven", "weave", "quilted"), "woven"),
    (("boxed", "crate"), "boxed"),
    (("bordered", "edged", "framed"), "bordered"),
    (("bolted", "pegged", "nailed", "rivet", "reinforced"), "bolted"),
    (("hazard",), "hazard"),
    (("circular", "circle", "donut", "round"), "circular"),
    (("arched", "arch"), "arched"),
    (("barred", "fortified", "gated"), "barred"),
    (("large_diamond", "diamond"), "diamond"),
    (("hexagon",), "hexagon"),
    (("herringbone", "zigzag"), "herringbone"),
    (("scaled", "scales"), "scales"),
    (("cracked", "broken", "fractured", "crunched", "damaged"), "cracked"),
    (("mossy", "ivy", "leafy", "lush", "flowery", "blooming"), "mossy"),
    (("polished", "bright", "smooth", "sanded", "cut"), "polished"),
    (("chiseled", "crafted", "decorated", "ornate", "fancy"), "ornate"),
    (("raster", "grid", "grill", "cross_haired", "crossed", "cross", "lattice"), "grid"),
    (("striped", "banded", "roped", "bundled", "firewood"), "striped"),
    (("panel", "paneled", "cornered", "windowed"), "panel"),
    (("hived",), "hived"),
    (("inlayed", "gilded", "golden"), "inlayed"),
    (("rough", "harsh", "disordered", "barky", "blocky", "cubed", "chipped", "heavy"), "rough"),
    (("sign",), "sign"),
    (("small", "tiny", "micro"), "mini_tiles"),
    (("square", "dual", "paved"), "tiles"),
    (("classic", "curled", "dark", "faded", "dusted", "dotted", "freckled"), "speckled"),
    (("leaded",), "leaded"),
    (("ancient", "ad_astra"), "ornate"),
]

# Sorted material keys longest-first for lookup.
_MAT_KEYS = sorted(MATERIAL_COLORS.keys(), key=len, reverse=True)


def parse_catalog() -> tuple[list[dict[str, Any]], list[tuple[str, str]]]:
    src = CATALOG_RS.read_text(encoding="utf-8")
    block_re = re.compile(
        r'BlockDef \{ id: "([^"]+)", template: "([^"]+)", props: PropsKind::(\w+), '
        r'wall_block: "([^"]*)", has_item: (true|false), light: (-?\d+), occludes: (-?\d+), '
        r'sounds: "([^"]*)", hardness: ([^,]+), resistance: ([^ }]+) \}'
    )
    blocks: list[dict[str, Any]] = []
    for m in block_re.finditer(src):
        blocks.append(
            {
                "id": m.group(1),
                "template": m.group(2),
                "props": m.group(3),
                "wall_block": m.group(4),
                "has_item": m.group(5) == "true",
                "light": int(m.group(6)),
                "occludes": int(m.group(7)),
                "sounds": m.group(8),
            }
        )
    tools_sec = src.split("PORTABLE_TOOLS")[1].split("];")[0]
    tools = re.findall(r'\("([^"]+)", "([^"]+)"\)', tools_sec)
    return blocks, tools


def block_shape(b: dict[str, Any]) -> str:
    t = b["template"]
    bid = b["id"]
    if b["props"] == "Workbench":
        return "workbench"
    if b["props"] == "Facing" and "lantern" in bid:
        return "special_lantern"
    if t.endswith("_stained_glass_pane") or t == "minecraft:glass_pane":
        return "glass_pane"
    if t.endswith("_stained_glass") or t == "minecraft:glass":
        return "glass"
    if t.endswith("_carpet"):
        return "carpet"
    if t.endswith("_door"):
        return "door"
    if t.endswith("_trapdoor"):
        return "trapdoor"
    if t.endswith("_wall_torch") or t == "minecraft:wall_torch":
        return "wall_torch"
    if t.endswith("_torch") or t == "minecraft:torch":
        return "torch"
    if t == "minecraft:lantern" or t == "minecraft:soul_lantern":
        return "lantern"
    if t.endswith("_log") or t.endswith("_stem") or t in ("minecraft:bone_block", "minecraft:hay_block"):
        return "pillar"
    if t.endswith("_leaves"):
        return "leaves"
    if t == "minecraft:barrel":
        return "barrel"
    if t == "minecraft:bookshelf":
        return "bookshelf"
    if t == "minecraft:carved_pumpkin":
        return "carved_pumpkin"
    if t == "minecraft:jack_o_lantern":
        return "jack_o_lantern"
    if t == "minecraft:redstone_lamp":
        return "redstone_lamp"
    if t == "minecraft:iron_bars":
        return "iron_bars"
    if t == "minecraft:ladder":
        return "ladder"
    if t == "minecraft:vine":
        return "vine"
    if t == "minecraft:lily_pad":
        return "lily_pad"
    if t == "minecraft:pointed_dripstone":
        return "dripstone"
    if t == "minecraft:cobweb":
        return "cobweb"
    if any(t.endswith(s) for s in ("_mushroom", "_fungus", "_roots", "_sprouts")):
        return "plant"
    if b["props"] == "Facing":
        return "facing_cube"
    return "cube"


def _material_key_for(b: dict[str, Any]) -> str:
    """Derive a stable, compact material key so matching wool/carpet, glass/pane, and bricks share PNGs."""
    bid = b["id"]
    tmpl = b["template"].split(":", 1)[1]
    sounds = b["sounds"].split(":", 1)[1] if b["sounds"] else ""

    # Use sounds override for TEMPLATE_FIXES blocks (basalt, deepslate, froglights, mushroom_block).
    base = sounds if sounds in MATERIAL_COLORS or sounds.endswith("_froglight") or sounds.endswith("_mushroom_block") else tmpl

    # Normalize shape variants to their parent material so pairs share 100% identical textures.
    if base.endswith("_carpet"):
        base = base[:-7] + "_wool"
    elif base.endswith("_stained_glass_pane"):
        base = base[:-5]
    elif base == "glass_pane":
        base = "glass"
    elif base == "wall_torch":
        base = "torch"
    elif base == "redstone_wall_torch":
        base = "redstone_torch"

    # Strip trailing generic suffixes for cleaner grouping.
    if base.endswith("_stained_glass"):
        return base[:-14] + "_glass"
    if base.endswith("_wool"):
        return base[:-5] + "_wool"
    if base.endswith("_concrete"):
        return base[:-9] + "_conc"
    if base.endswith("_glazed_terracotta"):
        return base[:-18] + "_glazed"
    if base.endswith("_terracotta"):
        return base[:-11] + "_tc"
    if base.endswith("_planks"):
        return base[:-7] + "_planks"
    if base.endswith("_log"):
        return base[:-4] + "_log"
    if base.endswith("_stem"):
        return base[:-5] + "_log"
    if base.endswith("_leaves"):
        return base[:-7] + "_leaves"
    if base.endswith("_door"):
        return base[:-5] + "_door"
    if base.endswith("_trapdoor"):
        return base[:-9] + "_trapdoor"
    if base == "waxed_copper_block":
        return "copper"
    if base.startswith("waxed_"):
        return base[6:]
    if base.endswith("_block") and base not in ("bone_block", "brown_mushroom_block", "red_mushroom_block"):
        return base[:-6]
    if base == "brown_mushroom_block":
        return "brown_shroom"
    if base == "red_mushroom_block":
        return "red_shroom"
    if base == "mushroom_stem":
        return "shroom_stem"
    if base == "torch":
        # Distinguish standing/wall torch wood/mineral color by block name!
        for k in ("acacia", "birch", "crimson", "dark_oak", "glow", "iron", "jungle", "spruce", "warped"):
            if bid.startswith(k):
                return f"torch_{k}"
        return "torch_oak"
    if base == "redstone_torch":
        for k in ("blue", "crimson", "green", "lightstick", "yellow"):
            if bid.startswith(k):
                return f"rtorch_{k}"
        return "rtorch_red"
    if base in ("lantern", "soul_lantern") or ("lantern" in bid and b["props"] == "Facing"):
        return "soul_lantern" if "soul" in bid else "lantern"
    return base


def _material_rgb(mat_key: str, bid: str) -> tuple[int, int, int]:
    # Strip our compact suffixes before looking up MATERIAL_COLORS.
    cleaned = mat_key
    for suf in ("_glass", "_wool", "_conc", "_glazed", "_tc", "_planks", "_log", "_leaves", "_door", "_trapdoor"):
        if cleaned.endswith(suf):
            cleaned = cleaned[: -len(suf)]
            break
    if cleaned == "brown_shroom":
        cleaned = "brown_mushroom"
    elif cleaned == "red_shroom":
        cleaned = "red_mushroom"
    elif cleaned == "shroom_stem":
        cleaned = "mushroom_stem"
    elif cleaned == "torch_glow":
        return (110, 236, 176)
    elif cleaned == "torch_iron":
        return (188, 194, 202)
    elif cleaned.startswith("torch_"):
        cleaned = cleaned[6:]
    elif cleaned == "rtorch_lightstick":
        return (112, 238, 224)
    elif cleaned.startswith("rtorch_"):
        cleaned = cleaned[7:]
    elif cleaned == "soul_lantern":
        return (84, 198, 214)
    elif cleaned == "lantern":
        return (236, 168, 62)

    if cleaned in MATERIAL_COLORS:
        return MATERIAL_COLORS[cleaned]
    for k in _MAT_KEYS:
        if k in cleaned:
            return MATERIAL_COLORS[k]
    return ca.pick_base_color("chipped", bid)


def _pattern_key_for(b: dict[str, Any], shape: str) -> str:
    bid = b["id"]
    if shape == "workbench":
        return "workbench"
    if shape == "special_lantern":
        if bid.startswith("big_"):
            return "big"
        if bid.startswith("donut_"):
            return "donut"
        if bid.startswith("tall_"):
            return "tall"
        return "wide"
    if shape in ("torch", "wall_torch"):
        return "redstone" if "redstone" in bid else "flame"
    if shape == "lantern":
        if "ender" in bid:
            return "ender"
        if "bowl" in bid:
            return "bowl"
        if "tube" in bid:
            return "tube"
        if "coal" in bid:
            return "coal"
        return "caged"

    # Strip template words before matching pattern so material words like "bricks" or "dark_oak" don't hijack pattern.
    tbase = b["template"].split(":", 1)[1]
    rem = bid
    for tok in (tbase, "borderless_bricks", "stained_glass_pane", "stained_glass", "glass_pane", "red_mushroom_block", "brown_mushroom_block", "mushroom_stem", "ochre_froglight", "pearlescent_froglight", "verdant_froglight", "dark_oak", "light_blue", "light_gray", "red_nether_bricks", "nether_bricks", "red_sandstone", "smooth_stone", "soul_sand", "end_stone", "bone_block", "bookshelf", "redstone_lamp", "hay_block", "lily_pad", "pointed_dripstone", "iron_bars", "cobweb", "nether_sprouts", "crimson_roots", "warped_roots", "crimson_fungus", "warped_fungus", "brown_mushroom", "red_mushroom"):
        rem = rem.replace(tok, " ")
    for color_word in ("white", "orange", "magenta", "light", "blue", "yellow", "lime", "pink", "gray", "cyan", "purple", "brown", "green", "red", "black"):
        rem = re.sub(rf"\b{color_word}\b", " ", rem)
    rem = re.sub(r"_+", "_", rem.strip(" _"))

    # Match longest/most-specific rules first
    for keys, pat in PATTERN_RULES:
        for kw in keys:
            if kw in rem:
                return pat

    if shape in ("glass", "glass_pane"):
        return "leaded"
    if shape in ("wool", "carpet"):
        return "woven"
    if shape == "leaves":
        return "leaves"
    if shape == "door":
        return "panel"
    if shape == "trapdoor":
        return "grid"
    if shape == "pillar":
        return "striped"
    if shape == "barrel":
        return "boxed"
    if shape == "bookshelf":
        return "bookshelf"
    if shape in ("carved_pumpkin", "jack_o_lantern"):
        return "carved"
    if shape == "redstone_lamp":
        return "grid"
    if shape == "iron_bars":
        return "barred"
    if shape == "ladder":
        return "ladder"
    if shape == "vine":
        return "vine"
    if shape == "lily_pad":
        return "lily_pad"
    if shape == "cobweb":
        return "cobweb"
    if shape == "dripstone":
        return "dripstone"
    if shape == "plant":
        return "plant"
    if shape == "cube":
        return "bricks" if "brick" in tbase else "smooth"
    return "smooth"


# ---------------------------------------------------------------------------
# Original 16x16 Clean-Room Decorative Pattern Renderers
# ---------------------------------------------------------------------------

def _noise_mul(seed: bytes, x: int, y: int, amp: float = 0.14) -> float:
    return (ca._noise(seed, x, y) - 0.5) * amp


def _render_pattern_opaque(seed: bytes, col: tuple[int, int, int], pat: str) -> Image.Image:
    t = ca._tint
    img = Image.new("RGBA", (16, 16))
    px = img.load()

    if pat == "bricks":
        mortar = t(col, 0.54)
        for y in range(16):
            row = y // 4
            off = 0 if row % 2 == 0 else 4
            for x in range(16):
                if y % 4 == 3 or (x + off) % 8 == 7:
                    px[x, y] = mortar
                else:
                    bv = (ca._noise(seed, (x + off) // 8, row) - 0.5) * 0.14
                    edge = 0.10 if y % 4 == 0 or (x + off) % 8 == 0 else (-0.06 if y % 4 == 2 else 0.0)
                    px[x, y] = t(col, 0.94 + bv + edge + _noise_mul(seed, x, y, 0.12))
        return img

    if pat == "mini_tiles":
        grout = t(col, 0.52)
        for y in range(16):
            for x in range(16):
                if x % 4 == 3 or y % 4 == 3:
                    px[x, y] = grout
                else:
                    bv = (ca._noise(seed, x // 4, y // 4) - 0.5) * 0.16
                    hi = 0.12 if (x % 4 == 0 and y % 4 < 2) or (y % 4 == 0 and x % 4 < 2) else 0.0
                    sh = -0.08 if (x % 4 == 2 or y % 4 == 2) else 0.0
                    px[x, y] = t(col, 0.95 + bv + hi + sh + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "tiles":
        grout = t(col, 0.48)
        for y in range(16):
            for x in range(16):
                if x in (7, 15) or y in (7, 15):
                    px[x, y] = grout
                else:
                    tx, ty = x % 8, y % 8
                    bv = (ca._noise(seed, x // 8, y // 8) - 0.5) * 0.12
                    hi = 0.12 if tx == 0 or ty == 0 else (-0.08 if tx == 6 or ty == 6 else 0.0)
                    px[x, y] = t(col, 0.96 + bv + hi + _noise_mul(seed, x, y, 0.10))
        return img

    if pat == "mosaic":
        grout = t(col, 0.50)
        for y in range(16):
            for x in range(16):
                if x in (0, 8) or y in (0, 8):
                    px[x, y] = grout
                elif (x + y) % 5 == 0:
                    px[x, y] = t(col, 1.18 + _noise_mul(seed, x, y, 0.08))
                else:
                    cv = 0.12 if ((x // 4 + y // 4) % 2 == 0) else -0.10
                    px[x, y] = t(col, 0.95 + cv + _noise_mul(seed, x, y, 0.12))
        return img

    if pat == "carved":
        for y in range(16):
            for x in range(16):
                b = min(x, y, 15 - x, 15 - y)
                if b == 0:
                    mul = 0.62 if (x == 15 or y == 15) else 0.82
                elif b == 1:
                    mul = 1.22 if (x == 1 or y == 1) else 0.68
                elif b == 3 or b == 4:
                    mul = 0.66 if b == 3 else 1.14
                elif 6 <= x <= 9 and 6 <= y <= 9:
                    mul = 1.16 if (x in (6, 9) or y in (6, 9)) else 0.78
                else:
                    mul = 0.94
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "pillar":
        for y in range(16):
            for x in range(16):
                if y in (0, 15):
                    mul = 0.58
                elif y in (1, 14):
                    mul = 1.18 if y == 1 else 0.72
                else:
                    flute = x % 4
                    mul = (1.16, 0.98, 0.78, 0.60)[flute]
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "pillar_top":
        for y in range(16):
            for x in range(16):
                d = max(abs(x - 7.5), abs(y - 7.5))
                if d > 6.6:
                    mul = 0.58
                elif d > 5.0:
                    mul = 1.14
                elif d > 3.2:
                    mul = 0.72
                elif d > 1.6:
                    mul = 1.06
                else:
                    mul = 0.84
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "bordered":
        for y in range(16):
            for x in range(16):
                b = min(x, y, 15 - x, 15 - y)
                if b == 0:
                    mul = 0.52
                elif b == 1:
                    mul = 1.24 if (x == 1 or y == 1) else 0.74
                elif b == 2:
                    mul = 0.70
                else:
                    mul = 0.98 + _noise_mul(seed, x, y, 0.14)
                px[x, y] = t(col, mul)
        return img

    if pat == "boxed":
        for y in range(16):
            for x in range(16):
                b = min(x, y, 15 - x, 15 - y)
                diag = abs(x - y) <= 0 or abs(x + y - 15) <= 0
                if b <= 1:
                    mul = 0.58 if b == 0 else 1.14
                elif diag:
                    mul = 0.72
                elif abs(x - y) == 1 or abs(x + y - 15) == 1:
                    mul = 1.08
                else:
                    mul = 0.92 + _noise_mul(seed, x, y, 0.12)
                px[x, y] = t(col, mul)
        return img

    if pat == "checkered":
        for y in range(16):
            for x in range(16):
                cell = (x // 4 + y // 4) % 2
                mul = 1.16 if cell == 0 else 0.72
                if x % 4 == 0 or y % 4 == 0:
                    mul += 0.06
                elif x % 4 == 3 or y % 4 == 3:
                    mul -= 0.08
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "cobbled":
        # Organic rounded cobblestone cells.
        mortar = t(col, 0.48)
        centers = [(2, 3), (8, 2), (13, 4), (3, 9), (9, 8), (14, 10), (2, 14), (8, 13), (13, 14)]
        for y in range(16):
            for x in range(16):
                dists = []
                for idx, (cx, cy) in enumerate(centers):
                    dx = min(abs(x - cx), 16 - abs(x - cx))
                    dy = min(abs(y - cy), 16 - abs(y - cy))
                    dists.append((dx * dx + dy * dy, idx))
                dists.sort()
                if dists[1][0] - dists[0][0] <= 3:
                    px[x, y] = mortar
                else:
                    cv = (ca._noise(seed, dists[0][1], 7) - 0.5) * 0.24
                    px[x, y] = t(col, 0.94 + cv + _noise_mul(seed, x, y, 0.12))
        return img

    if pat == "woven":
        for y in range(16):
            for x in range(16):
                bx, by = x // 4, y // 4
                horiz = (bx + by) % 2 == 0
                if horiz:
                    mul = 1.12 if y % 4 in (1, 2) else 0.62
                    if x % 4 == 0:
                        mul -= 0.12
                else:
                    mul = 1.06 if x % 4 in (1, 2) else 0.58
                    if y % 4 == 0:
                        mul -= 0.12
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "ornate":
        accent = ca._shift_hue(col, 0.08, 0.15, 0.18)
        for y in range(16):
            for x in range(16):
                b = min(x, y, 15 - x, 15 - y)
                dist = abs(x - 7.5) + abs(y - 7.5)
                if b == 0:
                    px[x, y] = t(col, 0.52)
                elif b == 1 and (x in (1, 2, 13, 14) and y in (1, 2, 13, 14)):
                    px[x, y] = t(accent, 1.18)
                elif b == 2:
                    px[x, y] = t(col, 0.68)
                elif 2.0 <= dist <= 3.6:
                    px[x, y] = t(accent, 1.12)
                elif dist < 2.0:
                    px[x, y] = t(col, 1.24)
                else:
                    px[x, y] = t(col, 0.92 + _noise_mul(seed, x, y, 0.10))
        return img

    if pat == "bolted":
        for y in range(16):
            for x in range(16):
                b = min(x, y, 15 - x, 15 - y)
                if b == 0:
                    mul = 0.50
                elif b == 1:
                    mul = 1.20 if (x == 1 or y == 1) else 0.70
                else:
                    mul = 0.96 - (x + y) / 60.0 + _noise_mul(seed, x, y, 0.08)
                if (x, y) in ((3, 3), (12, 3), (3, 12), (12, 12), (3, 7), (12, 7), (7, 3), (7, 12)):
                    mul = 0.44
                elif (x, y) in ((2, 2), (11, 2), (2, 11), (11, 11)):
                    mul = 1.28
                px[x, y] = t(col, mul)
        return img

    if pat == "hazard":
        yellow = (228, 194, 48)
        dark = (44, 44, 48)
        for y in range(16):
            for x in range(16):
                stripe = ((x + y) // 4) % 2 == 0
                if y < 2 or y > 13 or x < 1 or x > 14:
                    px[x, y] = t(col, 0.78 if y < 2 else 0.62)
                elif stripe:
                    px[x, y] = t(yellow, 0.96 + _noise_mul(seed, x, y, 0.08))
                else:
                    px[x, y] = t(dark, 1.0 + _noise_mul(seed, x, y, 0.10))
        return img

    if pat == "circular":
        for y in range(16):
            for x in range(16):
                r = math.hypot(x - 7.5, y - 7.5)
                if 5.2 <= r <= 6.8:
                    mul = 0.60
                elif 3.6 <= r < 5.2:
                    mul = 1.18
                elif r < 2.2:
                    mul = 0.72
                else:
                    mul = 0.94
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "arched":
        for y in range(16):
            for x in range(16):
                r = math.hypot(x - 7.5, y - 6.0)
                if (y >= 6 and (x in (2, 13))) or (y < 7 and 4.8 <= r <= 6.2):
                    mul = 0.56
                elif (y >= 6 and (x in (3, 12))) or (y < 7 and 3.8 <= r < 4.8):
                    mul = 1.20
                elif x in (0, 15) or y in (0, 15):
                    mul = 0.62
                else:
                    mul = 0.96 if (y >= 6 and 4 <= x <= 11) or r < 3.8 else 0.80
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "barred":
        for y in range(16):
            for x in range(16):
                if x % 4 == 0 or y in (0, 7, 15):
                    mul = 0.54
                elif x % 4 == 1:
                    mul = 1.14
                else:
                    mul = 0.92
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.10))
        return img

    if pat == "grid":
        for y in range(16):
            for x in range(16):
                if x % 3 == 0 or y % 3 == 0:
                    mul = 0.62
                else:
                    mul = 1.06 + _noise_mul(seed, x, y, 0.08)
                px[x, y] = t(col, mul)
        return img

    if pat == "scales":
        for y in range(16):
            row = y // 4
            off = 0 if row % 2 == 0 else 4
            for x in range(16):
                lx = (x + off) % 8 - 3.5
                ly = y % 4
                r = math.hypot(lx, ly * 1.15)
                if 2.9 <= r <= 3.9:
                    mul = 0.56
                elif r < 2.2:
                    mul = 1.14
                else:
                    mul = 0.90
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "herringbone":
        for y in range(16):
            for x in range(16):
                seg = ((x // 4) + (y // 4)) % 2
                v = (x + y) % 4 if seg == 0 else (x - y) % 4
                mul = 0.60 if v == 0 else (1.14 if v == 1 else 0.94)
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "diamond":
        for y in range(16):
            for x in range(16):
                d = (abs(x - 7.5) + abs(y - 7.5)) % 6.0
                if d < 1.1:
                    mul = 0.56
                elif d < 2.1:
                    mul = 1.18
                else:
                    mul = 0.94
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "hexagon":
        for y in range(16):
            row = y // 5
            off = 0 if row % 2 == 0 else 4
            for x in range(16):
                lx = (x + off) % 8
                ly = y % 5
                edge = (lx in (0, 7) and 1 <= ly <= 3) or (ly == 0 and lx in (2, 3, 4, 5)) or (ly == 4 and lx in (1, 6))
                mul = 0.54 if edge else (1.08 + _noise_mul(seed, x, y, 0.08))
                px[x, y] = t(col, mul)
        return img

    if pat == "striped":
        for y in range(16):
            for x in range(16):
                s = x % 4
                mul = (0.64, 1.14, 0.98, 0.80)[s]
                if y in (0, 15):
                    mul *= 0.86
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "panel":
        for y in range(16):
            for x in range(16):
                in_l = 2 <= x <= 6 and 2 <= y <= 13
                in_r = 9 <= x <= 13 and 2 <= y <= 13
                if x in (0, 15) or y in (0, 15):
                    mul = 0.56
                elif (x in (2, 6, 9, 13) and 2 <= y <= 13) or (y in (2, 13) and (2 <= x <= 6 or 9 <= x <= 13)):
                    mul = 0.64
                elif in_l or in_r:
                    mul = 1.08 if (x in (3, 10) or y == 3) else 0.92
                else:
                    mul = 0.84
                px[x, y] = t(col, mul + _noise_mul(seed, x, y, 0.08))
        return img

    if pat == "cracked":
        img = ca._block_stone(seed, col)
        px = img.load()
        crack = t(col, 0.36)
        hi = t(col, 1.18)
        cx, cy = 2 + seed[0] % 4, 1
        for _ in range(22):
            if 0 <= cx < 16 and 0 <= cy < 16:
                px[cx, cy] = crack
                if cx + 1 < 16:
                    px[cx + 1, cy] = hi
            dx = -1 if seed[cy % len(seed)] % 3 == 0 else (1 if seed[(cx + cy) % len(seed)] % 2 == 0 else 0)
            cx = (cx + dx) % 16
            cy = (cy + 1) % 16
        return img

    if pat == "mossy":
        img = _render_pattern_opaque(seed, col, "bricks")
        px = img.load()
        moss = (78, 122, 46)
        for y in range(16):
            for x in range(16):
                if ca._noise(seed + b":m", x // 2, y // 2) > 0.62 or (y > 11 and ca._noise(seed, x, y) > 0.52):
                    px[x, y] = t(moss, 0.82 + ca._noise(seed, x, y) * 0.42)
        return img

    if pat == "polished":
        for y in range(16):
            for x in range(16):
                b = min(x, y, 15 - x, 15 - y)
                if b == 0:
                    mul = 0.72 if (x == 15 or y == 15) else 1.18
                else:
                    sheen = 0.14 if 4 <= (x + y) <= 7 else (0.06 if 18 <= (x + y) <= 20 else 0.0)
                    mul = 0.98 + sheen + _noise_mul(seed, x, y, 0.06)
                px[x, y] = t(col, mul)
        return img

    if pat == "rough":
        for y in range(16):
            for x in range(16):
                n = ca._noise(seed, x, y)
                n2 = ca._noise(seed, x // 2, y // 2)
                mul = 0.68 + n * 0.36 + (n2 - 0.5) * 0.28
                px[x, y] = t(col, mul)
        return img

    if pat == "hived":
        return ca._block_hive(seed, col)

    if pat == "inlayed":
        gold = (228, 186, 62)
        for y in range(16):
            for x in range(16):
                if x in (0, 15) or y in (0, 15):
                    px[x, y] = t(col, 0.56)
                elif x in (2, 13) or y in (2, 13) or (x == y and 4 <= x <= 11):
                    px[x, y] = t(gold, 0.96 + _noise_mul(seed, x, y, 0.10))
                else:
                    px[x, y] = t(col, 0.94 + _noise_mul(seed, x, y, 0.10))
        return img

    if pat == "angry":
        img = _render_pattern_opaque(seed, col, "carved")
        px = img.load()
        dark = t(col, 0.30)
        # Stylized carved scowling eyes + brows + frown
        for x, y in [(4, 5), (5, 5), (6, 6), (9, 6), (10, 5), (11, 5), (4, 6), (5, 6), (10, 6), (11, 6), (5, 11), (6, 10), (7, 10), (8, 10), (9, 10), (10, 11)]:
            px[x, y] = dark
        return img

    if pat == "creeper":
        img = _render_pattern_opaque(seed, col, "bordered")
        px = img.load()
        dark = t(col, 0.28)
        for y in range(4, 7):
            for x in (4, 5, 6, 9, 10, 11):
                px[x, y] = dark
        for y in range(7, 10):
            for x in (7, 8):
                px[x, y] = dark
        for y in range(8, 13):
            for x in (5, 6, 9, 10):
                px[x, y] = dark
        for x in (7, 8):
            px[x, 9] = dark
            px[x, 10] = dark
        return img

    if pat == "sign":
        img = _render_pattern_opaque(seed, col, "bordered")
        px = img.load()
        hi = t(col, 1.32)
        for i in range(4, 12):
            px[i, 7] = hi
            px[i, 8] = hi
        for i in range(5, 11):
            px[7, i] = hi
            px[8, i] = hi
        return img

    if pat == "speckled":
        for y in range(16):
            for x in range(16):
                n = ca._noise(seed, x, y)
                mul = 1.24 if n > 0.86 else (0.64 if n < 0.14 else 0.94 + (n - 0.5) * 0.22)
                px[x, y] = t(col, mul)
        return img

    if pat == "bookshelf":
        img = ca._block_planks(seed, col)
        px = img.load()
        book_cols = [(164, 48, 44), (54, 108, 162), (72, 134, 62), (168, 124, 48), (118, 62, 148), (174, 86, 48)]
        for shelf_y in (1, 9):
            for bx in range(1, 15):
                if bx % 3 == 0:
                    continue
                bc = book_cols[(bx + shelf_y + seed[0]) % len(book_cols)]
                for by in range(shelf_y, shelf_y + 6):
                    px[bx, by] = t(bc, 0.88 if by == shelf_y + 5 else (1.15 if by == shelf_y + 1 else 1.0))
        return img

    # Default: smooth natural stone/grain
    return ca._block_stone(seed, col)


def _render_glass_pattern(seed: bytes, col: tuple[int, int, int], pat: str) -> Image.Image:
    t = ca._tint
    # Translucent interior fill (crisp stained glass readability!)
    fill = t(col, 1.02)[:3] + (88,)
    frame = t(col, 0.62)[:3] + (235,)
    lead = (48, 52, 58, 228)
    shine = t(col, 1.42, 28)[:3] + (210,)

    img = Image.new("RGBA", (16, 16), fill)
    px = img.load()

    # Outer frame
    for i in range(16):
        px[i, 0] = frame
        px[i, 15] = frame
        px[0, i] = frame
        px[15, i] = frame

    if pat == "arched":
        for y in range(1, 15):
            for x in range(1, 15):
                r = math.hypot(x - 7.5, y - 6.0)
                if (y >= 6 and x in (3, 12)) or (y < 7 and 4.6 <= r <= 5.8):
                    px[x, y] = lead
    elif pat == "circular":
        for y in range(1, 15):
            for x in range(1, 15):
                r = math.hypot(x - 7.5, y - 7.5)
                if 5.0 <= r <= 6.2 or 2.2 <= r <= 3.0:
                    px[x, y] = lead
    elif pat == "diamond":
        for y in range(1, 15):
            for x in range(1, 15):
                d = abs(x - 7.5) + abs(y - 7.5)
                if 5.5 <= d <= 6.8 or 2.2 <= d <= 3.2:
                    px[x, y] = lead
    elif pat in ("grid", "barred"):
        for i in range(1, 15):
            px[i, 5] = lead
            px[i, 10] = lead
            px[5, i] = lead
            px[10, i] = lead
    elif pat == "ornate":
        for i in range(1, 15):
            px[i, 8] = lead
            px[8, i] = lead
        for x, y in ((2, 2), (13, 2), (2, 13), (13, 13), (7, 7), (8, 7), (7, 8), (8, 8)):
            px[x, y] = lead
    elif pat in ("tiles", "mini_tiles", "checkered"):
        for i in range(1, 15):
            px[i, 7] = lead
            px[i, 8] = frame
            px[7, i] = lead
            px[8, i] = frame
    elif pat == "bordered":
        for i in range(2, 14):
            px[i, 2] = lead
            px[i, 13] = lead
            px[2, i] = lead
            px[13, i] = lead
    else:
        # Classic leaded glass diamond criss-cross
        for i in range(1, 15):
            if 1 <= i <= 14:
                px[i, 7] = lead
                px[7, i] = lead

    # Crisp diagonal glass highlights
    for x, y in ((2, 3), (3, 2), (3, 3), (12, 12), (11, 12)):
        if px[x, y][3] < 200:
            px[x, y] = shine
    return img


def _render_door_pattern(seed: bytes, col: tuple[int, int, int], pat: str) -> Image.Image:
    t = ca._tint
    img = Image.new("RGBA", (16, 16), t(col, 0.94))
    px = img.load()
    frame = t(col, 0.56)
    hi = t(col, 1.16)
    iron = (78, 82, 88, 255)
    for i in range(16):
        px[i, 0] = frame
        px[i, 15] = frame
        px[0, i] = frame
        px[15, i] = frame
    if pat in ("barred", "grid", "windowed"):
        for y in range(2, 7):
            for x in range(3, 13):
                if pat == "barred" and x % 3 == 0:
                    px[x, y] = iron
                elif pat == "grid" and (x == 7 or y == 4):
                    px[x, y] = frame
                else:
                    px[x, y] = (0, 0, 0, 0)
    else:
        for y in (2, 6, 9, 13):
            for x in range(3, 13):
                px[x, y] = frame if y in (6, 13) else hi
        for x in (3, 12):
            for y in range(2, 7):
                px[x, y] = frame
            for y in range(9, 14):
                px[x, y] = frame
    # Handle
    px[12, 8] = (214, 182, 66, 255)
    px[13, 8] = (158, 132, 42, 255)
    return img


def _render_trapdoor_pattern(seed: bytes, col: tuple[int, int, int], pat: str) -> Image.Image:
    t = ca._tint
    img = Image.new("RGBA", (16, 16), t(col, 0.92))
    px = img.load()
    frame = t(col, 0.54)
    for i in range(16):
        for b in (0, 1, 14, 15):
            px[i, b] = frame if b in (0, 15) else t(col, 1.08)
            px[b, i] = frame if b in (0, 15) else t(col, 1.08)
    for y in range(3, 13):
        for x in range(3, 13):
            if pat in ("barred", "grid"):
                if x % 3 == 0 or y % 3 == 0:
                    px[x, y] = frame
                else:
                    px[x, y] = (0, 0, 0, 0)
            elif pat in ("panel", "boxed", "bordered"):
                px[x, y] = t(col, 0.88 if (x + y) % 2 else 1.02)
            else:
                if (3 <= x <= 6 or 9 <= x <= 12) and (3 <= y <= 6 or 9 <= y <= 12):
                    px[x, y] = (0, 0, 0, 0)
                else:
                    px[x, y] = frame
    return img


def _render_torch(col: tuple[int, int, int], is_redstone: bool) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    stick_d = ca._tint(col, 0.55)
    stick_l = ca._tint(col, 0.92)
    for y in range(8, 16):
        px[7, y] = stick_l
        px[8, y] = stick_d
    if is_redstone:
        outer = ca._tint(col, 0.85)
        core = ca._tint(col, 1.38, 35)
    else:
        outer = (232, 132, 34, 255)
        core = (254, 232, 118, 255)
    for y in (5, 6, 7):
        px[7, y] = outer
        px[8, y] = outer
    px[7, 6] = core
    px[8, 6] = core
    px[7, 4] = outer
    px[8, 4] = core
    return img


def _render_lantern(col: tuple[int, int, int], pat: str) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    iron = (58, 62, 70, 255)
    iron_hi = (108, 114, 126, 255)
    glow = ca._tint(col, 1.18, 12)
    core = ca._tint(col, 1.45, 38)
    # Top hanging ring
    d.rectangle([7, 1, 8, 3], fill=iron_hi)
    # Lantern cap & base sized by special lantern variant
    if pat == "big":
        box = [3, 4, 12, 14]
    elif pat == "wide":
        box = [2, 6, 13, 13]
    elif pat == "tall":
        box = [5, 3, 10, 15]
    elif pat == "donut":
        box = [4, 5, 11, 13]
    else:
        box = [4, 4, 11, 13]
    x0, y0, x1, y1 = box
    d.rectangle([x0, y0, x1, y1], fill=iron)
    d.rectangle([x0 + 1, y0 + 2, x1 - 1, y1 - 2], fill=glow)
    d.rectangle([x0 + 2, y0 + 3, x1 - 2, y1 - 3], fill=core)
    if pat == "donut":
        d.rectangle([7, 8, 8, 10], fill=(0, 0, 0, 0))
    d.line([x0, y0, x1, y0], fill=iron_hi)
    return img


def _render_workbench(wb_id: str) -> Image.Image:
    base, accent = WORKBENCH_STYLES.get(wb_id, ((138, 106, 68), (212, 164, 62)))
    seed = ca._hash_bytes(f"cleanroom:chipped:wb:{wb_id}")
    img = ca._block_planks(seed, base)
    px = img.load()
    t = ca._tint
    # Decorative artisan tabletop edge + colored tool mat accent
    for x in range(16):
        px[x, 0] = t(base, 0.48)
        px[x, 1] = t(accent, 1.05)
        px[x, 2] = t(accent, 0.85)
        px[x, 15] = t(base, 0.48)
    for y in range(4, 12):
        for x in range(4, 12):
            if y in (4, 11) or x in (4, 11):
                px[x, y] = t(accent, 0.72)
            elif (x + y) % 3 == 0:
                px[x, y] = t(accent, 1.18)
    return img


def _render_cutout_misc(seed: bytes, col: tuple[int, int, int], shape: str) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    d = ImageDraw.Draw(img)
    t = ca._tint

    if shape == "iron_bars":
        for y in range(16):
            for x in (2, 7, 13):
                px[x, y] = t(col, 0.65)
                if x + 1 < 16:
                    px[x + 1, y] = t(col, 1.12)
        for y in (3, 12):
            d.line([0, y, 15, y], fill=t(col, 0.82))
        return img
    if shape == "ladder":
        rail = t(col, 0.72)
        rung = t(col, 1.08)
        d.rectangle([2, 0, 3, 15], fill=rail)
        d.rectangle([12, 0, 13, 15], fill=rail)
        for y in (2, 6, 10, 14):
            d.rectangle([3, y, 12, y + 1], fill=rung)
        return img
    if shape == "vine":
        for y in range(16):
            for x in range(16):
                if ca._noise(seed, x, y) > 0.56 and abs(x - 7.5 + math.sin(y * 0.6) * 2.5) < 5:
                    px[x, y] = t(col, 0.75 + ca._noise(seed, x, y) * 0.48)
        return img
    if shape == "lily_pad":
        d.ellipse([1, 1, 14, 14], fill=t(col, 0.96))
        d.ellipse([3, 3, 12, 12], fill=t(col, 1.12))
        d.polygon([(8, 8), (15, 5), (15, 11)], fill=(0, 0, 0, 0))
        return img
    if shape == "cobweb":
        c = (232, 236, 240, 215)
        d.line([0, 0, 15, 15], fill=c)
        d.line([15, 0, 0, 15], fill=c)
        d.line([8, 0, 8, 15], fill=c)
        d.line([0, 8, 15, 8], fill=c)
        d.ellipse([4, 4, 11, 11], outline=c)
        return img
    if shape == "dripstone":
        for y in range(16):
            half = max(1, int(round((15 - y) / 3.2)))
            for x in range(8 - half, 8 + half):
                if 0 <= x < 16:
                    px[x, y] = t(col, 0.80 + (8 - abs(x - 8)) * 0.04 + _noise_mul(seed, x, y, 0.14))
        return img
    # plant (mushroom / fungus / roots / sprouts)
    return ca._item_sprite(seed, "sapling", col)


def _render_tool_icon(tool_id: str) -> Image.Image:
    seed = ca._hash_bytes(f"cleanroom:chipped:tool:{tool_id}")
    if tool_id == "alchemy_book":
        return ca._item_sprite(seed, "book", (166, 78, 198))
    if tool_id == "chisel":
        return ca._item_sprite(seed, "pickaxe", (184, 192, 202))
    if tool_id == "multimeter":
        return ca._item_sprite(seed, "plate", (218, 172, 54))
    if tool_id == "needles":
        return ca._item_sprite(seed, "rod", (206, 214, 224))
    if tool_id == "saw":
        return ca._item_sprite(seed, "axe", (176, 184, 194))
    if tool_id == "watering_can":
        return ca._item_sprite(seed, "bottle", (196, 114, 72))
    return ca._item_sprite(seed, "gem", (180, 180, 180))


def synthesize_block_texture(shape: str, mat_key: str, pat_key: str, bid: str, col: tuple[int, int, int]) -> Image.Image:
    seed = ca._hash_bytes(f"cleanroom:chipped:{mat_key}:{pat_key}")
    if shape == "workbench":
        return _render_workbench(bid)
    if shape in ("torch", "wall_torch"):
        return _render_torch(col, pat_key == "redstone")
    if shape in ("lantern", "special_lantern"):
        return _render_lantern(col, pat_key)
    if shape in ("glass", "glass_pane"):
        return _render_glass_pattern(seed, col, pat_key)
    if shape == "leaves":
        return ca._block_leaves(seed, col)
    if shape == "door":
        return _render_door_pattern(seed, col, pat_key)
    if shape == "trapdoor":
        return _render_trapdoor_pattern(seed, col, pat_key)
    if shape in ("iron_bars", "ladder", "vine", "lily_pad", "cobweb", "dripstone", "plant"):
        return _render_cutout_misc(seed, col, shape)
    if shape == "barrel":
        return _render_pattern_opaque(seed, col, "boxed")
    if shape == "bookshelf":
        return _render_pattern_opaque(seed, col, "bookshelf")
    if shape == "jack_o_lantern":
        img = _render_pattern_opaque(seed, (216, 126, 36), "striped")
        px = img.load()
        glow = (254, 232, 92, 255)
        for x, y in [(4, 5), (5, 5), (10, 5), (11, 5), (7, 8), (8, 8), (4, 11), (5, 11), (6, 11), (7, 11), (8, 11), (9, 11), (10, 11), (11, 11)]:
            px[x, y] = glow
        return img
    if shape == "carved_pumpkin":
        img = _render_pattern_opaque(seed, (206, 116, 32), "striped")
        px = img.load()
        dark = (68, 36, 14, 255)
        for x, y in [(4, 5), (5, 5), (10, 5), (11, 5), (7, 8), (8, 8), (4, 11), (5, 11), (6, 11), (7, 11), (8, 11), (9, 11), (10, 11), (11, 11)]:
            px[x, y] = dark
        return img
    if shape == "redstone_lamp":
        return _render_pattern_opaque(seed, (222, 168, 82), "inlayed")
    return _render_pattern_opaque(seed, col, pat_key)


# ---------------------------------------------------------------------------
# Blockstate & Model Emitters
# ---------------------------------------------------------------------------

def _write_json(path: Path, data: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def _facing_rot(facing: str) -> int:
    return {"north": 0, "east": 90, "south": 180, "west": 270}[facing]


def _emit_block_assets(bid: str, shape: str, tex_ref: str) -> str:
    """Emit blockstate + block model(s) for `bid`. Returns the item model target ref."""
    bs_path = ASSETS_DIR / "blockstates" / f"{bid}.json"
    mb_dir = ASSETS_DIR / "models" / "block"
    mi_path = ASSETS_DIR / "models" / "item" / f"{bid}.json"
    item_def_path = ASSETS_DIR / "items" / f"{bid}.json"

    if shape == "glass_pane":
        base = f"chipped:block/{bid}_pane"
        _write_json(
            bs_path,
            {
                "multipart": [
                    {"apply": {"model": f"{base}_post"}},
                    {"when": {"north": "true"}, "apply": {"model": f"{base}_side"}},
                    {"when": {"east": "true"}, "apply": {"model": f"{base}_side", "y": 90}},
                    {"when": {"south": "true"}, "apply": {"model": f"{base}_side_alt"}},
                    {"when": {"west": "true"}, "apply": {"model": f"{base}_side_alt", "y": 90}},
                    {"when": {"north": "false"}, "apply": {"model": f"{base}_noside"}},
                    {"when": {"east": "false"}, "apply": {"model": f"{base}_noside_alt"}},
                    {"when": {"south": "false"}, "apply": {"model": f"{base}_noside_alt", "y": 90}},
                    {"when": {"west": "false"}, "apply": {"model": f"{base}_noside", "y": 270}},
                ]
            },
        )
        for suffix, parent, textures in [
            ("post", "minecraft:block/template_glass_pane_post", {"edge": tex_ref, "pane": tex_ref}),
            ("side", "minecraft:block/template_glass_pane_side", {"edge": tex_ref, "pane": tex_ref}),
            ("side_alt", "minecraft:block/template_glass_pane_side_alt", {"edge": tex_ref, "pane": tex_ref}),
            ("noside", "minecraft:block/template_glass_pane_noside", {"pane": tex_ref}),
            ("noside_alt", "minecraft:block/template_glass_pane_noside_alt", {"pane": tex_ref}),
        ]:
            _write_json(mb_dir / f"{bid}_pane_{suffix}.json", {"parent": parent, "textures": textures})
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    if shape == "iron_bars":
        base = f"chipped:block/{bid}"
        _write_json(
            bs_path,
            {
                "multipart": [
                    {"apply": {"model": f"{base}_post"}},
                    {"when": {"north": "true"}, "apply": {"model": f"{base}_side"}},
                    {"when": {"east": "true"}, "apply": {"model": f"{base}_side", "y": 90}},
                    {"when": {"south": "true"}, "apply": {"model": f"{base}_side_alt"}},
                    {"when": {"west": "true"}, "apply": {"model": f"{base}_side_alt", "y": 90}},
                ]
            },
        )
        for suffix, parent in [
            ("post", "minecraft:block/iron_bars_post"),
            ("side", "minecraft:block/iron_bars_side"),
            ("side_alt", "minecraft:block/iron_bars_side_alt"),
        ]:
            _write_json(mb_dir / f"{bid}_{suffix}.json", {"parent": parent, "textures": {"bars": tex_ref, "edge": tex_ref, "particle": tex_ref}})
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    if shape == "carpet":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/carpet", "textures": {"wool": tex_ref}})
        _write_json(bs_path, {"variants": {"": {"model": f"chipped:block/{bid}"}}})
        _write_json(mi_path, {"parent": f"chipped:block/{bid}"})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:block/{bid}"}})
        return f"chipped:block/{bid}"

    if shape == "workbench":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex_ref}})
        variants = {}
        for f in ("north", "east", "south", "west"):
            for m in ("main", "side"):
                variants[f"facing={f},model={m}"] = {"model": f"chipped:block/{bid}", "y": _facing_rot(f)}
        _write_json(bs_path, {"variants": variants})
        _write_json(mi_path, {"parent": f"chipped:block/{bid}"})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:block/{bid}"}})
        return f"chipped:block/{bid}"

    if shape in ("facing_cube", "special_lantern", "carved_pumpkin", "jack_o_lantern"):
        parent = "minecraft:block/cross" if shape == "special_lantern" else "minecraft:block/cube_all"
        tex_key = "cross" if shape == "special_lantern" else "all"
        _write_json(mb_dir / f"{bid}.json", {"parent": parent, "textures": {tex_key: tex_ref}})
        variants = {f"facing={f}": {"model": f"chipped:block/{bid}", "y": _facing_rot(f)} for f in ("north", "east", "south", "west")}
        _write_json(bs_path, {"variants": variants})
        if shape == "special_lantern":
            _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
            _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
            return f"chipped:item/{bid}"
        _write_json(mi_path, {"parent": f"chipped:block/{bid}"})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:block/{bid}"}})
        return f"chipped:block/{bid}"

    if shape == "lantern":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/cross", "textures": {"cross": tex_ref}})
        _write_json(
            bs_path,
            {
                "variants": {
                    "hanging=false": {"model": f"chipped:block/{bid}"},
                    "hanging=true": {"model": f"chipped:block/{bid}"},
                }
            },
        )
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    if shape == "torch":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/template_torch", "textures": {"torch": tex_ref}})
        _write_json(bs_path, {"variants": {"": {"model": f"chipped:block/{bid}"}}})
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    if shape == "wall_torch":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/template_torch_wall", "textures": {"torch": tex_ref}})
        _write_json(
            bs_path,
            {
                "variants": {
                    "facing=east": {"model": f"chipped:block/{bid}"},
                    "facing=south": {"model": f"chipped:block/{bid}", "y": 90},
                    "facing=west": {"model": f"chipped:block/{bid}", "y": 180},
                    "facing=north": {"model": f"chipped:block/{bid}", "y": 270},
                }
            },
        )
        return ""

    if shape == "trapdoor":
        for suf, parent in [
            ("bottom", "minecraft:block/template_orientable_trapdoor_bottom"),
            ("top", "minecraft:block/template_orientable_trapdoor_top"),
            ("open", "minecraft:block/template_orientable_trapdoor_open"),
        ]:
            _write_json(mb_dir / f"{bid}_{suf}.json", {"parent": parent, "textures": {"texture": tex_ref}})
        variants = {}
        for f in ("north", "east", "south", "west"):
            y = _facing_rot(f)
            variants[f"facing={f},half=bottom,open=false"] = {"model": f"chipped:block/{bid}_bottom", "y": y}
            variants[f"facing={f},half=top,open=false"] = {"model": f"chipped:block/{bid}_top", "y": y}
            variants[f"facing={f},half=bottom,open=true"] = {"model": f"chipped:block/{bid}_open", "y": y}
            variants[f"facing={f},half=top,open=true"] = {"model": f"chipped:block/{bid}_open", "y": y}
        _write_json(bs_path, {"variants": variants})
        _write_json(mi_path, {"parent": f"chipped:block/{bid}_bottom"})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:block/{bid}_bottom"}})
        return f"chipped:block/{bid}_bottom"

    if shape == "door":
        for suf, parent in [
            ("bottom_left", "minecraft:block/door_bottom_left"),
            ("bottom_left_open", "minecraft:block/door_bottom_left_open"),
            ("bottom_right", "minecraft:block/door_bottom_right"),
            ("bottom_right_open", "minecraft:block/door_bottom_right_open"),
            ("top_left", "minecraft:block/door_top_left"),
            ("top_left_open", "minecraft:block/door_top_left_open"),
            ("top_right", "minecraft:block/door_top_right"),
            ("top_right_open", "minecraft:block/door_top_right_open"),
        ]:
            _write_json(mb_dir / f"{bid}_{suf}.json", {"parent": parent, "textures": {"bottom": tex_ref, "top": tex_ref}})
        variants = {}
        for f in ("east", "south", "west", "north"):
            base_y = {"east": 0, "south": 90, "west": 180, "north": 270}[f]
            for half in ("lower", "upper"):
                hp = "bottom" if half == "lower" else "top"
                for hinge in ("left", "right"):
                    for op in ("false", "true"):
                        if op == "false":
                            y = base_y
                            suf = f"{hp}_{hinge}"
                        else:
                            y = (base_y + (90 if hinge == "left" else 270)) % 360
                            suf = f"{hp}_{hinge}_open"
                        variants[f"facing={f},half={half},hinge={hinge},open={op}"] = {"model": f"chipped:block/{bid}_{suf}", "y": y}
        _write_json(bs_path, {"variants": variants})
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    if shape == "pillar":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/cube_column", "textures": {"end": tex_ref, "side": tex_ref}})
        _write_json(
            bs_path,
            {
                "variants": {
                    "axis=y": {"model": f"chipped:block/{bid}"},
                    "axis=z": {"model": f"chipped:block/{bid}", "x": 90},
                    "axis=x": {"model": f"chipped:block/{bid}", "x": 90, "y": 90},
                }
            },
        )
        _write_json(mi_path, {"parent": f"chipped:block/{bid}"})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:block/{bid}"}})
        return f"chipped:block/{bid}"

    if shape == "barrel":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex_ref}})
        variants = {}
        for op in ("false", "true"):
            variants[f"facing=up,open={op}"] = {"model": f"chipped:block/{bid}"}
            variants[f"facing=down,open={op}"] = {"model": f"chipped:block/{bid}", "x": 180}
            for f in ("north", "east", "south", "west"):
                variants[f"facing={f},open={op}"] = {"model": f"chipped:block/{bid}", "x": 90, "y": _facing_rot(f)}
        _write_json(bs_path, {"variants": variants})
        _write_json(mi_path, {"parent": f"chipped:block/{bid}"})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:block/{bid}"}})
        return f"chipped:block/{bid}"

    if shape == "redstone_lamp":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex_ref}})
        _write_json(
            bs_path,
            {"variants": {"lit=false": {"model": f"chipped:block/{bid}"}, "lit=true": {"model": f"chipped:block/{bid}"}}},
        )
        _write_json(mi_path, {"parent": f"chipped:block/{bid}"})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:block/{bid}"}})
        return f"chipped:block/{bid}"

    if shape == "ladder":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/ladder", "textures": {"texture": tex_ref, "particle": tex_ref}})
        variants = {f"facing={f}": {"model": f"chipped:block/{bid}", "y": _facing_rot(f)} for f in ("north", "east", "south", "west")}
        _write_json(bs_path, {"variants": variants})
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    if shape == "vine":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/vine", "textures": {"vine": tex_ref, "particle": tex_ref}})
        _write_json(
            bs_path,
            {
                "multipart": [
                    {"when": {"north": "true"}, "apply": {"model": f"chipped:block/{bid}"}},
                    {"when": {"east": "true"}, "apply": {"model": f"chipped:block/{bid}", "y": 90}},
                    {"when": {"south": "true"}, "apply": {"model": f"chipped:block/{bid}", "y": 180}},
                    {"when": {"west": "true"}, "apply": {"model": f"chipped:block/{bid}", "y": 270}},
                    {"when": {"up": "true"}, "apply": {"model": f"chipped:block/{bid}", "x": 270}},
                ]
            },
        )
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    if shape in ("plant", "cobweb", "dripstone"):
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/cross", "textures": {"cross": tex_ref}})
        _write_json(bs_path, {"variants": {"": {"model": f"chipped:block/{bid}"}}})
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    if shape == "lily_pad":
        _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/lily_pad", "textures": {"texture": tex_ref, "particle": tex_ref}})
        _write_json(bs_path, {"variants": {"": {"model": f"chipped:block/{bid}"}}})
        _write_json(mi_path, {"parent": "minecraft:item/generated", "textures": {"layer0": tex_ref}})
        _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:item/{bid}"}})
        return f"chipped:item/{bid}"

    # Default: cube, glass, leaves, bookshelf
    _write_json(mb_dir / f"{bid}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex_ref}})
    _write_json(bs_path, {"variants": {"": {"model": f"chipped:block/{bid}"}}})
    _write_json(mi_path, {"parent": f"chipped:block/{bid}"})
    _write_json(item_def_path, {"model": {"type": "minecraft:model", "model": f"chipped:block/{bid}"}})
    return f"chipped:block/{bid}"


# Compact shared (material_family, pattern_style) bank for opaque blocks.
# Keeps all 2,139 blocks, 7 workbenches, 14 torch styles, 15 lantern styles,
# 17 glass colors (x2 lead patterns), 11 door/trapdoor woods, 6 leaves, and 8 plants
# within <= 350 unique block PNGs while preserving cohesive clean-room pixel art.
OPAQUE_MAT_FAMILY: dict[str, str] = {
    # White / pale mineral
    "white_wool": "white", "white_conc": "white", "white_tc": "white", "white_glazed": "white",
    "snow": "white", "quartz": "white", "calcite": "white", "diorite": "white", "bone_block": "white",
    # Light gray / iron
    "light_gray_wool": "light_gray", "light_gray_conc": "light_gray", "light_gray_tc": "light_gray", "light_gray_glazed": "light_gray",
    "smooth_stone": "light_gray", "clay": "light_gray", "iron": "light_gray", "raw_iron": "light_gray",
    # Gray / stone
    "gray_wool": "gray", "gray_conc": "gray", "gray_tc": "gray", "gray_glazed": "gray",
    "stone": "gray", "andesite": "gray", "cobblestone": "gray", "gravel": "gray", "lodestone": "gray",
    "tuff": "gray", "mossy_cobblestone": "gray", "mossy_stone_bricks": "gray",
    # Dark slate / obsidian
    "deepslate": "slate", "basalt": "slate", "blackstone": "slate", "gilded_blackstone": "slate",
    "coal": "slate", "netherite": "slate", "obsidian": "slate", "crying_obsidian": "slate",
    # Black
    "black_wool": "black", "black_conc": "black", "black_tc": "black", "black_glazed": "black",
    # Brown / earth
    "brown_wool": "brown", "brown_conc": "brown", "brown_tc": "brown", "brown_glazed": "brown",
    "dirt": "brown", "mud": "brown", "mud_bricks": "brown", "packed_mud": "brown",
    "soul_sand": "brown", "dripstone": "brown", "brown_shroom": "brown", "ancient_debris": "brown",
    # Terracotta / copper / brick
    "bricks": "terracotta", "terracotta": "terracotta", "granite": "terracotta",
    "red_sandstone": "terracotta", "raw_copper": "terracotta", "copper": "terracotta", "exposed_copper": "terracotta",
    # Red / nether
    "red_wool": "red", "red_conc": "red", "red_tc": "red", "red_glazed": "red",
    "netherrack": "red", "nether_bricks": "red", "red_nether_bricks": "red",
    "redstone": "red", "red_shroom": "red", "nether_wart": "red", "magma": "red",
    # Orange
    "orange_wool": "orange", "orange_conc": "orange", "orange_tc": "orange", "orange_glazed": "orange",
    "pumpkin": "orange", "shroomlight": "orange", "redstone_lamp": "orange",
    # Sand / amber / gold
    "sand": "amber", "sandstone": "amber", "end_stone": "amber",
    "gold": "amber", "raw_gold": "amber", "glowstone": "amber", "hay": "amber",
    "ochre_froglight": "amber", "sponge": "amber",
    # Yellow
    "yellow_wool": "yellow", "yellow_conc": "yellow", "yellow_tc": "yellow", "yellow_glazed": "yellow",
    # Lime
    "lime_wool": "lime", "lime_conc": "lime", "lime_tc": "lime", "lime_glazed": "lime",
    "melon": "lime", "moss": "lime", "verdant_froglight": "lime",
    # Green
    "green_wool": "green", "green_conc": "green", "green_tc": "green", "green_glazed": "green",
    "dried_kelp": "green", "emerald": "green",
    # Cyan / prismarine / oxidized copper
    "cyan_wool": "cyan", "cyan_conc": "cyan", "cyan_tc": "cyan", "cyan_glazed": "cyan",
    "prismarine": "cyan", "dark_prismarine": "cyan", "oxidized_copper": "cyan",
    "weathered_copper": "cyan", "warped_wart": "cyan", "sea_lantern": "cyan",
    # Light blue / ice / diamond
    "light_blue_wool": "light_blue", "light_blue_conc": "light_blue", "light_blue_tc": "light_blue", "light_blue_glazed": "light_blue",
    "ice": "light_blue", "packed_ice": "light_blue", "blue_ice": "light_blue", "diamond": "light_blue",
    # Blue / lapis
    "blue_wool": "blue", "blue_conc": "blue", "blue_tc": "blue", "blue_glazed": "blue", "lapis": "blue",
    # Purple / amethyst / purpur
    "purple_wool": "purple", "purple_conc": "purple", "purple_tc": "purple", "purple_glazed": "purple",
    "amethyst": "purple", "purpur": "purple",
    # Magenta
    "magenta_wool": "magenta", "magenta_conc": "magenta", "magenta_tc": "magenta", "magenta_glazed": "magenta",
    "pearlescent_froglight": "magenta",
    # Pink / cherry
    "pink_wool": "pink", "pink_conc": "pink", "pink_tc": "pink", "pink_glazed": "pink",
    "cherry_planks": "pink", "cherry_log": "pink", "stripped_cherry_log": "pink",
    # Wood families
    "oak_planks": "wood_oak", "oak_log": "wood_oak", "stripped_oak_log": "wood_oak",
    "jungle_planks": "wood_oak", "jungle_log": "wood_oak", "stripped_jungle_log": "wood_oak",
    "acacia_planks": "wood_oak", "acacia_log": "wood_oak", "stripped_acacia_log": "wood_oak",
    "barrel": "wood_oak", "bookshelf": "wood_oak",
    "spruce_planks": "wood_spruce", "spruce_log": "wood_spruce", "stripped_spruce_log": "wood_spruce",
    "dark_oak_planks": "wood_spruce", "dark_oak_log": "wood_spruce", "stripped_dark_oak_log": "wood_spruce",
    "mangrove_planks": "wood_spruce", "mangrove_log": "wood_spruce", "stripped_mangrove_log": "wood_spruce",
    "birch_planks": "wood_pale", "birch_log": "wood_pale", "stripped_birch_log": "wood_pale",
    "bamboo_planks": "wood_pale", "mushroom_log": "wood_pale",
    "crimson_planks": "wood_crimson", "crimson_log": "wood_crimson", "stripped_crimson_log": "wood_crimson",
    "warped_planks": "wood_warped", "warped_log": "wood_warped", "stripped_warped_log": "wood_warped",
}

OPAQUE_FAMILY_COLORS: dict[str, tuple[int, int, int]] = {
    "white": (234, 232, 226),
    "light_gray": (166, 166, 168),
    "gray": (122, 124, 126),
    "slate": (66, 66, 74),
    "black": (32, 30, 36),
    "brown": (120, 86, 60),
    "terracotta": (158, 96, 72),
    "red": (148, 42, 38),
    "orange": (216, 118, 44),
    "amber": (218, 184, 92),
    "yellow": (226, 204, 58),
    "lime": (118, 186, 52),
    "green": (68, 116, 52),
    "cyan": (64, 148, 146),
    "light_blue": (118, 182, 232),
    "blue": (48, 82, 168),
    "purple": (134, 78, 168),
    "magenta": (188, 88, 168),
    "pink": (226, 148, 168),
    "wood_oak": (164, 124, 76),
    "wood_spruce": (104, 72, 46),
    "wood_pale": (198, 180, 128),
    "wood_crimson": (128, 56, 86),
    "wood_warped": (48, 134, 128),
}

OPAQUE_PAT_FAMILY: dict[str, str] = {
    "bricks": "bricks",
    "tiles": "tiles", "mini_tiles": "tiles", "mosaic": "tiles", "checkered": "tiles",
    "carved": "carved", "angry": "carved", "creeper": "carved", "sign": "carved",
    "ornate": "ornate", "inlayed": "ornate", "hazard": "ornate", "hived": "ornate",
    "scales": "ornate", "diamond": "ornate", "hexagon": "ornate",
    "grid": "grid", "barred": "grid",
    "bookshelf": "bookshelf",
    "striped": "striped", "pillar": "striped", "pillar_top": "striped", "herringbone": "striped",
    "bordered": "bordered", "panel": "bordered", "boxed": "bordered", "bolted": "bordered",
    "circular": "bordered", "arched": "bordered",
    "woven": "woven",
    "rough": "rough", "cobbled": "rough", "cracked": "rough", "mossy": "rough", "speckled": "rough",
    "smooth": "smooth", "polished": "smooth",
}

GLASS_PAT_FAMILY: dict[str, str] = {
    "ornate": "ornate", "arched": "ornate", "circular": "ornate", "diamond": "ornate",
    "leaded": "leaded", "bordered": "leaded", "grid": "leaded", "mini_tiles": "leaded",
    "tiles": "leaded", "woven": "leaded",
}


def generate_all() -> dict[str, int]:
    blocks, tools = parse_catalog()

    # Clean assets/chipped completely before regenerating 100% clean-room assets.
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    (ASSETS_DIR / "textures" / "block").mkdir(parents=True, exist_ok=True)
    (ASSETS_DIR / "textures" / "item").mkdir(parents=True, exist_ok=True)

    # Synthesize & deduplicate block PNGs via compact (group, material_family, pattern_family).
    written_blk_pngs: dict[str, str] = {}
    lang: dict[str, str] = {
        "itemGroup.chipped": "Chipped",
        "itemGroup.chipped.chipped": "Chipped",
    }

    shape_tex_group = {
        "carpet": "opaque",
        "cube": "opaque",
        "facing_cube": "opaque",
        "barrel": "opaque",
        "bookshelf": "opaque",
        "pillar": "opaque",
        "redstone_lamp": "opaque",
        "carved_pumpkin": "pumpkin_carved",
        "jack_o_lantern": "pumpkin_lit",
        "glass": "glass",
        "glass_pane": "glass",
        "torch": "torch",
        "wall_torch": "torch",
        "lantern": "lantern",
        "special_lantern": "lantern",
        "leaves": "leaves",
        "door": "door",
        "trapdoor": "trapdoor",
        "workbench": "workbench",
        "iron_bars": "iron_bars",
        "ladder": "ladder",
        "vine": "vine",
        "lily_pad": "lily_pad",
        "cobweb": "cobweb",
        "dripstone": "dripstone",
        "plant": "plant",
    }

    pane_count = 0
    for b in blocks:
        bid = b["id"]
        shape = block_shape(b)
        if shape == "glass_pane":
            pane_count += 1
        mat_key = _material_key_for(b)
        pat_key = _pattern_key_for(b, shape)
        grp = shape_tex_group.get(shape, "opaque")

        synth_shape = shape
        synth_mat = mat_key
        synth_pat = pat_key
        override_col: tuple[int, int, int] | None = None

        if grp == "workbench":
            png_name = f"wb_{bid}"
        elif grp == "opaque":
            fam_mat = OPAQUE_MAT_FAMILY.get(mat_key, mat_key)
            if shape == "bookshelf":
                fam_pat = "bookshelf"
            elif shape == "redstone_lamp":
                fam_pat = "ornate"
                fam_mat = "orange"
            elif shape == "barrel":
                fam_pat = "bordered"
                fam_mat = "wood_oak"
            else:
                fam_pat = OPAQUE_PAT_FAMILY.get(pat_key, "smooth")
            png_name = f"{fam_mat}__{fam_pat}"
            synth_shape = "cube"
            synth_mat = fam_mat
            synth_pat = fam_pat
            override_col = OPAQUE_FAMILY_COLORS.get(fam_mat)
        elif grp == "glass":
            fam_pat = GLASS_PAT_FAMILY.get(pat_key, "leaded")
            png_name = f"glass_{mat_key}__{fam_pat}"
            synth_pat = fam_pat
        elif grp == "door":
            png_name = f"door_{mat_key}__panel"
            synth_pat = "panel"
        elif grp == "trapdoor":
            png_name = f"trapdoor_{mat_key}__grid"
            synth_pat = "grid"
        elif grp == "leaves":
            png_name = f"leaves_{mat_key}__leaves"
            synth_pat = "leaves"
        elif grp == "plant":
            plant_fam = {
                "crimson_roots": "crimson_fungus",
                "warped_roots": "warped_fungus",
            }.get(mat_key, mat_key)
            png_name = f"plant_{plant_fam}__plant"
            synth_mat = plant_fam
            synth_pat = "plant"
        elif grp == "torch":
            png_name = f"torch_{mat_key}__{pat_key}"
        elif grp == "lantern":
            lan_pat = pat_key if pat_key in ("big", "wide", "tall", "donut") else "caged"
            png_name = f"lantern_{mat_key}__{lan_pat}"
            synth_pat = lan_pat
        else:
            png_name = grp

        if png_name not in written_blk_pngs:
            col = override_col if override_col is not None else _material_rgb(synth_mat, bid)
            img = synthesize_block_texture(synth_shape, synth_mat, synth_pat, bid, col)
            ca.save_png(img, ASSETS_DIR / "textures" / "block" / f"{png_name}.png")
            written_blk_pngs[png_name] = f"chipped:block/{png_name}"

        _emit_block_assets(bid, shape, written_blk_pngs[png_name])
        lang[f"block.chipped.{bid}"] = ca.title_case_id(bid)

    # Portable tools (6 standalone items)
    for tool_id, _wb in tools:
        img = _render_tool_icon(tool_id)
        ca.save_png(img, ASSETS_DIR / "textures" / "item" / f"{tool_id}.png")
        _write_json(
            ASSETS_DIR / "models" / "item" / f"{tool_id}.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"chipped:item/{tool_id}"}},
        )
        _write_json(
            ASSETS_DIR / "items" / f"{tool_id}.json",
            {"model": {"type": "minecraft:model", "model": f"chipped:item/{tool_id}"}},
        )
        lang[f"item.chipped.{tool_id}"] = ca.title_case_id(tool_id)

    _write_json(ASSETS_DIR / "lang" / "en_us.json", lang)

    stats = {
        "blocks": len(blocks),
        "tools": len(tools),
        "unique_block_pngs": len(written_blk_pngs),
        "item_pngs": len(tools),
        "glass_panes": pane_count,
        "lang_keys": len(lang),
    }
    print(f"[CLEAN_ROOM_ORIGINAL] Generated {stats}")
    return stats


if __name__ == "__main__":
    generate_all()
