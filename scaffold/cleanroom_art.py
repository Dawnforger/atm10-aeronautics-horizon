#!/usr/bin/env python3
"""100% clean-room original 16x16 Minecraft-style pixel art & JSON asset engine.

NEVER opens, reads, traces, or copies any upstream ARR jar!
Every sprite, blockstate, model, MC 26.4.1 items/*.json, and lang entry is
synthesized deterministically from `(mod_id, asset_name, category_hint)` alone.
"""
from __future__ import annotations

import colorsys
import hashlib
import json
import math
from pathlib import Path
from typing import Any

from PIL import Image, ImageDraw

# 18-color Dyenamics + 16 vanilla dye palette (standard public color names).
COLOR_PALETTE: dict[str, tuple[int, int, int]] = {
    # Vanilla 16
    "white": (238, 240, 242),
    "orange": (232, 128, 38),
    "magenta": (196, 82, 182),
    "light_blue": (72, 174, 218),
    "yellow": (238, 206, 56),
    "lime": (118, 198, 42),
    "pink": (238, 148, 178),
    "gray": (78, 84, 90),
    "light_gray": (154, 158, 156),
    "cyan": (34, 148, 156),
    "purple": (132, 58, 176),
    "blue": (56, 78, 178),
    "brown": (122, 78, 46),
    "green": (82, 124, 46),
    "red": (178, 48, 44),
    "black": (36, 38, 44),
    # Dyenamics 18
    "peach": (238, 168, 128),
    "aquamarine": (68, 206, 184),
    "fluorescent": (214, 242, 76),
    "mint": (118, 224, 168),
    "maroon": (128, 32, 46),
    "bubblegum": (244, 114, 196),
    "lavender": (172, 142, 224),
    "persimmon": (214, 92, 42),
    "cherenkov": (54, 194, 242),
    "amber": (234, 168, 38),
    "honey": (228, 182, 68),
    "ultramarine": (48, 72, 212),
    "spring_green": (116, 218, 92),
    "rose": (212, 68, 108),
    "navy": (34, 48, 106),
    "icy_blue": (166, 218, 242),
    "wine": (104, 34, 72),
    "conifer": (62, 108, 66),
    # Common metals / materials / ATM / magic themes
    "allthemodium": (232, 184, 52),
    "vibranium": (46, 206, 164),
    "unobtainium": (162, 72, 232),
    "copper": (198, 116, 78),
    "exposed_copper": (156, 126, 104),
    "weathered_copper": (108, 152, 118),
    "oxidized_copper": (82, 162, 134),
    "brass": (208, 174, 84),
    "bronze": (178, 124, 68),
    "steel": (108, 116, 126),
    "iron": (196, 200, 204),
    "gold": (236, 198, 62),
    "diamond": (92, 222, 214),
    "emerald": (56, 198, 102),
    "netherite": (68, 60, 64),
    "silver": (196, 210, 222),
    "tin": (178, 194, 198),
    "lead": (92, 98, 118),
    "nickel": (198, 194, 152),
    "uranium": (118, 188, 68),
    "osmium": (146, 176, 198),
    "platinum": (172, 212, 236),
    "iridium": (212, 218, 232),
    "zinc": (174, 192, 178),
    "aluminum": (208, 214, 222),
    "ruby": (204, 48, 72),
    "sapphire": (56, 98, 212),
    "peridot": (118, 196, 62),
    "cinnabar": (196, 62, 48),
    "fluorite": (142, 192, 226),
    "sulfur": (222, 214, 78),
    "salt": (234, 232, 226),
    "enderium": (38, 132, 128),
    "signalum": (214, 84, 38),
    "lumium": (236, 222, 126),
    "invar": (162, 168, 158),
    "electrum": (222, 206, 98),
    "constantan": (194, 142, 98),
    "skyroot": (148, 126, 96),
    "holystone": (182, 186, 182),
    "zanite": (132, 82, 212),
    "gravitite": (206, 96, 184),
    "ambrosium": (238, 222, 88),
    "valkyrie": (224, 218, 196),
    "aether": (142, 202, 238),
    "edelwood": (68, 48, 38),
    "aurum": (218, 168, 72),
    "arcane": (118, 86, 188),
    "xychorium": (62, 128, 224),
    "dark": (54, 52, 66),
    "oak": (166, 132, 84),
    "spruce": (112, 82, 52),
    "birch": (198, 182, 136),
    "jungle": (162, 114, 78),
    "acacia": (176, 98, 56),
    "dark_oak": (76, 52, 32),
    "mangrove": (124, 62, 52),
    "cherry": (224, 174, 178),
    "bamboo": (194, 178, 86),
    "crimson": (138, 54, 82),
    "warped": (52, 134, 128),
    "honeycomb": (232, 174, 48),
    "wax": (228, 210, 142),
    "blood": (164, 34, 42),
    "slime": (112, 202, 84),
    "soul": (92, 184, 188),
    "frost": (162, 220, 244),
    "fire": (236, 108, 34),
}

# Precompute deterministic longest-first keyword match order.
_COLOR_KEYS = sorted(COLOR_PALETTE.keys(), key=len, reverse=True)


def _hash_bytes(seed: str) -> bytes:
    return hashlib.sha256(seed.encode("utf-8")).digest()


def _noise(seed: bytes, x: int, y: int) -> float:
    h = hashlib.blake2b(seed + bytes([x & 255, y & 255]), digest_size=2).digest()
    return int.from_bytes(h, "little") / 65535.0


def _clamp(v: float) -> int:
    return max(0, min(255, int(round(v))))


def _tint(rgb: tuple[int, int, int], mul: float, add: int = 0) -> tuple[int, int, int, int]:
    return (_clamp(rgb[0] * mul + add), _clamp(rgb[1] * mul + add), _clamp(rgb[2] * mul + add), 255)


def _outline(rgb: tuple[int, int, int]) -> tuple[int, int, int, int]:
    return _tint(rgb, 0.36)


def _shift_hue(rgb: tuple[int, int, int], dh: float, ds: float = 0.0, dv: float = 0.0) -> tuple[int, int, int]:
    h, s, v = colorsys.rgb_to_hsv(rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0)
    h = (h + dh) % 1.0
    s = max(0.0, min(1.0, s + ds))
    v = max(0.0, min(1.0, v + dv))
    r, g, b = colorsys.hsv_to_rgb(h, s, v)
    return (_clamp(r * 255), _clamp(g * 255), _clamp(b * 255))


def pick_base_color(mod_id: str, name: str, override: tuple[int, int, int] | None = None) -> tuple[int, int, int]:
    if override is not None:
        return override
    low = name.lower()
    for key in _COLOR_KEYS:
        if key in low:
            # Slight per-name hue/value wobble so adjacent items remain visually distinct.
            h = _hash_bytes(f"{mod_id}:{name}")
            return _shift_hue(COLOR_PALETTE[key], (h[0] / 255.0 - 0.5) * 0.05, 0.0, (h[1] / 255.0 - 0.5) * 0.08)
    # Derive cohesive per-mod hue band plus deterministic per-item offset.
    mh = _hash_bytes(f"mod:{mod_id}")
    nh = _hash_bytes(f"{mod_id}:{name}")
    base_hue = (mh[0] / 255.0 + (nh[0] / 255.0 - 0.5) * 0.35) % 1.0
    sat = 0.38 + (nh[1] / 255.0) * 0.42
    val = 0.52 + (nh[2] / 255.0) * 0.36
    r, g, b = colorsys.hsv_to_rgb(base_hue, sat, val)
    return (_clamp(r * 255), _clamp(g * 255), _clamp(b * 255))


def infer_category(name: str, is_block: bool = False) -> str:
    low = name.lower()
    if any(k in low for k in ("sword", "blade", "katana", "saber", "scythe", "dagger", "cleaver")):
        return "sword"
    if any(k in low for k in ("pickaxe", "hammer", "paxel")):
        return "pickaxe"
    if any(k in low for k in ("axe", "hatchet", "saw")):
        return "axe"
    if any(k in low for k in ("shovel", "spade")):
        return "shovel"
    if any(k in low for k in ("hoe", "sickle")):
        return "hoe"
    if any(k in low for k in ("helmet", "hat", "crown", "hood", "cap")):
        return "helmet"
    if any(k in low for k in ("chestplate", "tunic", "robe", "vest", "backpack", "pack")):
        return "chest"
    if any(k in low for k in ("leggings", "pants")):
        return "leggings"
    if any(k in low for k in ("boots", "shoes", "sandals")):
        return "boots"
    if any(k in low for k in ("ingot", "bar")):
        return "ingot"
    if any(k in low for k in ("nugget", "coin", "token", "chip")):
        return "nugget"
    if any(k in low for k in ("dust", "powder", "flour", "sugar", "spice", "salt")):
        return "dust"
    if any(k in low for k in ("gem", "crystal", "diamond", "ruby", "sapphire", "shard", "essence")):
        return "gem"
    if any(k in low for k in ("raw_", "clump", "dirty", "crushed")):
        return "raw_ore"
    if any(k in low for k in ("gear", "cog", "wheel")):
        return "gear"
    if any(k in low for k in ("rod", "stick", "wand", "staff", "torch", "handle", "pole")):
        return "rod"
    if any(k in low for k in ("plate", "sheet", "card", "upgrade", "module", "disk")):
        return "plate"
    if any(k in low for k in ("bucket", "flask", "bottle", "potion", "vial", "elixir", "jar", "jug", "drink", "juice", "milk", "tea")):
        return "bottle"
    if any(k in low for k in ("honeycomb", "comb")):
        return "comb"
    if any(k in low for k in ("seed", "berry", "fruit", "apple", "pear", "peach", "plum", "cherry", "mango", "lemon", "lime", "orange", "food", "pie", "cake", "bread", "soup", "cheese", "butter", "cookie", "muffin")):
        return "food"
    if any(k in low for k in ("sapling", "sprout", "flower", "herb", "plant", "vine", "bush", "crop", "stem", "weed", "fern")):
        return "sapling"
    if any(k in low for k in ("leaf", "leaves", "foliage")):
        return "leaves"
    if any(k in low for k in ("log", "bark", "stem", "wood")):
        return "log" if is_block else "planks"
    if any(k in low for k in ("plank", "board", "table", "chair", "desk", "bench", "cabinet", "shelf", "drawer", "chest", "crate", "barrel", "sofa", "couch", "stool")):
        return "planks"
    if any(k in low for k in ("ore", "deposit")):
        return "ore"
    if any(k in low for k in ("glass", "pane", "window", "ice")):
        return "glass"
    if any(k in low for k in ("wool", "carpet", "cushion", "seat", "sail", "fabric", "cloth", "banner", "bed")):
        return "wool"
    if any(k in low for k in ("brick", "tile", "paver", "mosaic")):
        return "bricks"
    if any(k in low for k in ("machine", "controller", "generator", "furnace", "centrifuge", "extractor", "collector", "projector", "core", "coil", "engine", "pump", "tank", "hopper", "crafter", "oven", "stove", "fridge", "toaster", "blender")):
        return "machine"
    if any(k in low for k in ("hive", "nest", "alveary", "expansion_box")):
        return "hive"
    if any(k in low for k in ("ring", "amulet", "charm", "orb", "sphere", "pearl", "egg")):
        return "orb"
    if any(k in low for k in ("book", "tome", "scroll", "map", "paper", "contract", "blueprint", "guide")):
        return "book"
    if is_block:
        if any(k in low for k in ("block", "casing", "frame", "metal", "alloy")):
            return "metal_block"
        return "stone"
    return "gem"


def _block_stone(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            n = _noise(seed, x, y)
            n2 = _noise(seed, x // 2, y // 2)
            mul = 0.78 + n * 0.22 + (n2 - 0.5) * 0.16
            if x == 0 or y == 0:
                mul += 0.08
            elif x == 15 or y == 15:
                mul -= 0.08
            px[x, y] = _tint(col, mul)
    return img


def _block_metal(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            border = x in (0, 15) or y in (0, 15)
            inner = x in (1, 14) or y in (1, 14)
            diag = (x + y) / 30.0
            n = (_noise(seed, x, y) - 0.5) * 0.08
            if border:
                mul = 0.56 if (x == 15 or y == 15) else 0.74
            elif inner:
                mul = 1.24 if (x == 1 or y == 1) else 0.70
            else:
                mul = 1.08 - diag * 0.26 + n
                if 3 <= x <= 5 and 3 <= y <= 5:
                    mul += 0.14
            # Corner rivets
            if (x, y) in ((2, 2), (13, 2), (2, 13), (13, 13)):
                mul = 0.52
            px[x, y] = _tint(col, mul)
    return img


def _block_ore(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    stone = _block_stone(seed + b":s", (128, 130, 134))
    px = stone.load()
    hi = _tint(col, 1.26)
    mid = _tint(col, 1.0)
    lo = _tint(col, 0.62)
    # 5–7 crisp ore clusters
    n_clusters = 5 + (seed[0] % 3)
    for i in range(n_clusters):
        cx = 2 + (seed[(i * 2 + 1) % len(seed)] % 12)
        cy = 2 + (seed[(i * 2 + 2) % len(seed)] % 12)
        for dx, dy in ((0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)):
            x, y = cx + dx, cy + dy
            if 1 <= x <= 14 and 1 <= y <= 14:
                if dx == 0 and dy == 0:
                    px[x, y] = hi
                elif dx == 1 and dy == 0 or dx == 0 and dy == 1:
                    px[x, y] = mid
                elif _noise(seed, x + i, y) > 0.45:
                    px[x, y] = lo
    return stone


def _block_planks(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    seams = {3, 7, 11, 15}
    for y in range(16):
        band = y // 4
        band_mul = 0.90 + (band % 2) * 0.08 + (_noise(seed, band, 0) - 0.5) * 0.10
        joint = 2 + (seed[band % len(seed)] % 12)
        for x in range(16):
            grain = math.sin((x + band * 3) * 0.7) * 0.04 + (_noise(seed, x, y) - 0.5) * 0.08
            if y in seams or x == joint:
                px[x, y] = _tint(col, 0.56)
            elif (y - 1) in seams or y == 0:
                px[x, y] = _tint(col, band_mul + 0.10 + grain)
            else:
                px[x, y] = _tint(col, band_mul + grain)
    return img


def _block_log(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    bark = _shift_hue(col, 0.0, -0.08, -0.14)
    for y in range(16):
        for x in range(16):
            stripe = _noise(seed, x, y // 3)
            fine = (_noise(seed, x, y) - 0.5) * 0.12
            if x % 4 == 0 and stripe > 0.35:
                mul = 0.60 + fine
            elif x % 4 == 1:
                mul = 1.08 + fine
            else:
                mul = 0.86 + stripe * 0.2 + fine
            px[x, y] = _tint(bark, mul)
    return img


def _block_leaves(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    for y in range(16):
        for x in range(16):
            n = _noise(seed, x, y)
            if n < 0.22 and (x + y) % 2 == 0:
                continue  # crisp cutout leaf holes
            cluster = _noise(seed, x // 2, y // 2)
            mul = 0.66 + cluster * 0.42 + (n - 0.5) * 0.16
            px[x, y] = _tint(col, mul)
    return img


def _block_bricks(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    mortar = _tint(col, 0.55)
    for y in range(16):
        row = y // 4
        offset = 0 if row % 2 == 0 else 4
        for x in range(16):
            if y % 4 == 3 or (x + offset) % 8 == 7:
                px[x, y] = mortar
            else:
                n = (_noise(seed, x, y) - 0.5) * 0.14
                b_var = (_noise(seed, (x + offset) // 8, row) - 0.5) * 0.14
                hi = 0.08 if y % 4 == 0 or (x + offset) % 8 == 0 else 0.0
                px[x, y] = _tint(col, 0.94 + n + b_var + hi)
    return img


def _block_wool(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            weave = 0.07 if ((x + y) % 2 == 0) else -0.05
            n = (_noise(seed, x, y) - 0.5) * 0.14
            px[x, y] = _tint(col, 0.96 + weave + n)
    return img


def _block_glass(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16), _tint(col, 1.0)[:3] + (72,))
    px = img.load()
    frame = _tint(col, 0.85)[:3] + (235,)
    shine = _tint(col, 1.38, 25)[:3] + (220,)
    for i in range(16):
        px[i, 0] = frame
        px[i, 15] = frame
        px[0, i] = frame
        px[15, i] = frame
    for x, y in ((3, 3), (4, 3), (3, 4), (11, 12), (12, 11), (12, 12)):
        px[x, y] = shine
    return img


def _block_machine(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = _block_metal(seed, _shift_hue(col, 0.0, -0.35, -0.06))
    px = img.load()
    accent = _shift_hue(col, 0.0, 0.25, 0.18)
    # Recessed dark screen / vent panel
    for y in range(4, 12):
        for x in range(3, 13):
            if y in (4, 11) or x in (3, 12):
                px[x, y] = (34, 38, 44, 255)
            elif y % 2 == 0:
                px[x, y] = (52, 58, 66, 255)
            else:
                px[x, y] = (40, 44, 52, 255)
    # Glowing status LEDs & accent bar
    for x in range(5, 11):
        px[x, 6] = _tint(accent, 1.15)
    px[4, 9] = (72, 232, 118, 255)
    px[6, 9] = _tint(accent, 1.25)
    px[11, 9] = (238, 186, 56, 255)
    return img


def _block_hive(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = _block_planks(seed, (198, 146, 58))
    px = img.load()
    # Honey entrance slot + wax accents
    for x in range(4, 12):
        px[x, 7] = (44, 30, 18, 255)
        px[x, 8] = (34, 22, 12, 255)
    for x in (5, 7, 9, 10):
        px[x, 9] = _tint(col, 1.15)
    for y in (1, 14):
        for x in range(16):
            px[x, y] = _tint((152, 104, 38), 0.92 + (_noise(seed, x, y) - 0.5) * 0.1)
    return img


def _draw_pixels(img: Image.Image, rows: list[str], palette: dict[str, tuple[int, int, int, int]]) -> Image.Image:
    px = img.load()
    for y, row in enumerate(rows[:16]):
        for x, ch in enumerate(row[:16]):
            if ch in palette:
                px[x, y] = palette[ch]
    return img


def _item_sprite(seed: bytes, cat: str, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    pal = {
        "O": _outline(col),
        "M": _tint(col, 1.0),
        "H": _tint(col, 1.32, 18),
        "S": _tint(col, 0.72),
        "W": (146, 98, 52, 255),
        "D": (84, 54, 28, 255),
        "G": (214, 232, 240, 220),
    }

    if cat == "ingot":
        rows = [
            "................",
            "................",
            "................",
            "................",
            ".....OOOOOOOO...",
            "....OHHHHHHHMO..",
            "...OHMMMMMMMSMO.",
            "..OHMMMMMMMMSSMO",
            "..OMSSSSSSSSSSSO",
            "..OSSSSSSSSSSSSO",
            "...OOOOOOOOOOOO.",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "nugget":
        rows = [
            "................",
            "................",
            "................",
            "................",
            ".......OOOO.....",
            "......OHHHMO....",
            ".....OHMMMMSO...",
            ".....OMMMSSSO...",
            "......OMSSSO....",
            ".......OOOO.....",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "dust":
        d = ImageDraw.Draw(img)
        for i in range(42):
            rx = 3 + int(_noise(seed, i, 1) * 10)
            ry = 5 + int(_noise(seed, i, 2) * 8)
            dist = abs(rx - 8) + abs(ry - 10)
            if dist <= 6:
                mul = 0.75 + _noise(seed, rx, ry) * 0.55
                d.point((rx, ry), fill=_tint(col, mul))
        d.rectangle([5, 11, 10, 12], fill=_tint(col, 0.65))
        return img
    if cat == "sword":
        rows = [
            "..............OO",
            ".............OHO",
            "............OHMO",
            "...........OHMSO",
            "..........OHMSO.",
            ".........OHMSO..",
            "........OHMSO...",
            ".......OHMSO....",
            "...OO.OHMSO.....",
            "...OHOHMOO......",
            "....OOMOO.......",
            "...DWOMO........",
            "..DWO.OO........",
            ".DWO............",
            ".DO.............",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "pickaxe":
        rows = [
            ".....OOOOOO.....",
            "...OOHHHHHHOO...",
            "..OHMMSSSSMMMO..",
            "....OO...OWHMO..",
            ".........OWOMO..",
            "........DWO.OO..",
            ".......DWO......",
            "......DWO.......",
            ".....DWO........",
            "....DWO.........",
            "...DWO..........",
            "..DWO...........",
            ".DWO............",
            ".DO.............",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat in ("axe", "hoe"):
        rows = [
            "......OOOOO.....",
            ".....OHHHHMO....",
            "....OHMMMMSMO...",
            "....OHMMMWSSOO..",
            ".....OODWOOOO...",
            "......DWO.......",
            ".....DWO........",
            "....DWO.........",
            "...DWO..........",
            "..DWO...........",
            ".DWO............",
            ".DO.............",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "shovel":
        rows = [
            "...........OOO..",
            "..........OHHMO.",
            ".........OHMMSO.",
            ".........OMSSSO.",
            "........OWOMOO..",
            ".......DWO.O....",
            "......DWO.......",
            ".....DWO........",
            "....DWO.........",
            "...DWO..........",
            "..DWO...........",
            ".DWO............",
            ".DO.............",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "helmet":
        rows = [
            "................",
            "................",
            ".....OOOOOO.....",
            "...OOHHHHHHOO...",
            "..OHMMMMMMMMMO..",
            "..OMMMSSSSSSMO..",
            "..OMMO....OMMO..",
            "..OMMO....OMMO..",
            "..OSSO....OSSO..",
            "...OO......OO...",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "chest":
        rows = [
            "................",
            "..OOOO....OOOO..",
            ".OHMMOO..OOMMHO.",
            ".OHMMMOOOOMMMHO.",
            ".OHMMMMMMMMMMHO.",
            "..OOMMMMMMMMOO..",
            "...OMMMHHMMMO...",
            "...OMMMMMMMMO...",
            "...OSSSSSSSSO...",
            "...OSSSSSSSSO...",
            "...OSSSSSSSSO...",
            "...OSSSSSSSSO...",
            "....OOOOOOOO....",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "leggings":
        rows = [
            "................",
            "...OOOOOOOOOO...",
            "..OHMMMMMMMMMO..",
            "..OMMMMMMMMMMO..",
            "..OMMMSSSSMMMO..",
            "..OMMO....OMMO..",
            "..OMMO....OMMO..",
            "..OMSO....OSMO..",
            "..OMSO....OSMO..",
            "..OSSO....OSSO..",
            "..OSSO....OSSO..",
            "..OOOO....OOOO..",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "boots":
        rows = [
            "................",
            "................",
            "................",
            "...OOO....OOO...",
            "..OHHMO..OHHMO..",
            "..OMMMO..OMMMO..",
            "..OMMSO..OMMSO..",
            ".OOMSSO..OSSMOO.",
            ".OHMSSO..OSSMHO.",
            ".OSSSSO..OSSSSO.",
            ".OOOOOO..OOOOOO.",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "rod":
        rows = [
            ".............OO.",
            "............OHO.",
            "...........OHMO.",
            "..........OMSO..",
            ".........OMSO...",
            "........OMSO....",
            ".......OMSO.....",
            "......OMSO......",
            ".....OMSO.......",
            "....OMSO........",
            "...OMSO.........",
            "..OMSO..........",
            "..OOO...........",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "plate":
        rows = [
            "................",
            "................",
            "..OOOOOOOOOOOO..",
            ".OHHHHHHHHHHHHO.",
            ".OHMMMMMMMMMMHO.",
            ".OHMSSSSSSSSMHO.",
            ".OHMSMMMMMMSMSO.",
            ".OHMSMMMMMMSMSO.",
            ".OHMSSSSSSSSMHO.",
            ".OHMMMMMMMMMMHO.",
            ".OSSSSSSSSSSSSO.",
            "..OOOOOOOOOOOO..",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "bottle":
        rows = [
            "......WWWW......",
            "......DDDD......",
            "......OGGO......",
            "......OGGO......",
            ".....OGGGGO.....",
            "....OGHHHHGO....",
            "...OGHMMMMHGO...",
            "...OGMMMMMMGO...",
            "...OGMMMMMSGO...",
            "...OGSSSSSSGO...",
            "...OGSSSSSSGO...",
            "....OSSSSSSO....",
            ".....OOOOOO.....",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "gear":
        rows = [
            "......OOOO......",
            "......OMMO......",
            "..OO..OMMO..OO..",
            ".OHMOOOHHOOMMHO.",
            ".OHMMMMMMMMMMHO.",
            "..OOMMOOOOMMOO..",
            "OOOHMO....OMHOOO",
            "OHMMSO....OSSMHO",
            "OMSSMO....OMSSMO",
            "OOOSMO....OMSOOO",
            "..OOMMOOOOMMOO..",
            ".OHMMMMMMMMMMHO.",
            ".OSSSSSOOSSSSSO.",
            "..OO..OSSO..OO..",
            "......OOOO......",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "comb":
        rows = [
            "................",
            ".....OOOOOO.....",
            "...OOHHHHHHOO...",
            "..OHMSMSMSMSHO..",
            ".OHMSHSHSHSHSHO.",
            ".OHMSMSMSMSMSHO.",
            ".OHMSHSHSHSHSHO.",
            ".OHMSMSMSMSMSHO.",
            "..OHSSSSSSSSHO..",
            "...OSSSSSSSSO...",
            ".....OOOOOO.....",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "book":
        rows = [
            "................",
            "...OOOOOOOOOO...",
            "..OHHHHHHHHHO...",
            ".OHMMMMMMMMMHO..",
            ".OHMMHHMMHHMHO..",
            ".OHMMMMMMMMMHO..",
            ".OHMMSSSSSSMHO..",
            ".OHMMMMMMMMMHO..",
            ".OHMMSSSSSSMHO..",
            ".OSSSSSSSSSSSO..",
            ".ODGGGGGGGGGGD..",
            "..OOOOOOOOOOOO..",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    if cat == "sapling":
        stem = (84, 128, 48, 255)
        leaf = _tint(col, 1.0)
        leaf_hi = _tint(col, 1.25)
        d = ImageDraw.Draw(img)
        d.rectangle([7, 9, 8, 14], fill=stem)
        d.ellipse([4, 3, 11, 10], fill=leaf)
        d.ellipse([5, 4, 9, 7], fill=leaf_hi)
        return img
    if cat in ("food", "orb"):
        rows = [
            "................",
            "................",
            ".....OOOOOO.....",
            "...OOHHHHHHOO...",
            "..OHHMMMMMMMHO..",
            "..OHMMMMMMMMMO..",
            "..OMMMMMMMMMMO..",
            "..OMMMMMMMMMSO..",
            "..OMMMMMMMMMSO..",
            "...OSSSSSSSSO...",
            "....OSSSSSSO....",
            ".....OOOOOO.....",
            "................",
            "................",
            "................",
            "................",
        ]
        if cat == "food":
            img = _draw_pixels(img, rows, pal)
            img.putpixel((7, 1), (86, 138, 52, 255))
            img.putpixel((8, 1), (68, 108, 40, 255))
            img.putpixel((8, 2), (102, 72, 42, 255))
            return img
        return _draw_pixels(img, rows, pal)
    if cat == "raw_ore":
        rows = [
            "................",
            "................",
            "......OOOOO.....",
            "....OOHHHHHO....",
            "...OHMMSSSSMO...",
            "..OHMMHHMMMMSO..",
            "..OMMMHHMMMMMO..",
            "...OMMMMMMMMSO..",
            "...OSSSSSSSSO...",
            "....OOSSSSOO....",
            "......OOOO......",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]
        return _draw_pixels(img, rows, pal)
    # Default: crisp faceted crystal/gem
    rows = [
        "................",
        ".......OO.......",
        "......OHHO......",
        ".....OHHMHO.....",
        "....OHHHMMMO....",
        "...OHHMMMMMSO...",
        "..OHMMMMMMMMMO..",
        "..OMMMMMMMMMMO..",
        "...OMMMMMMMSO...",
        "....OMMMMSSO....",
        ".....OMMSSO.....",
        "......OSSO......",
        ".......OO.......",
        "................",
        "................",
        "................",
    ]
    return _draw_pixels(img, rows, pal)


def make_texture(
    mod_id: str,
    name: str,
    *,
    is_block: bool = False,
    category: str | None = None,
    color: tuple[int, int, int] | None = None,
) -> Image.Image:
    """Generate a deterministic 16x16 RGBA clean-room pixel-art sprite."""
    seed = _hash_bytes(f"cleanroom:{mod_id}:{name}:{'b' if is_block else 'i'}")
    col = pick_base_color(mod_id, name, override=color)
    cat = category or infer_category(name, is_block=is_block)

    if is_block:
        if cat == "ore":
            return _block_ore(seed, col)
        if cat == "metal_block":
            return _block_metal(seed, col)
        if cat == "planks":
            return _block_planks(seed, col)
        if cat == "log":
            return _block_log(seed, col)
        if cat == "leaves":
            return _block_leaves(seed, col)
        if cat == "bricks":
            return _block_bricks(seed, col)
        if cat == "wool":
            return _block_wool(seed, col)
        if cat == "glass":
            return _block_glass(seed, col)
        if cat == "machine":
            return _block_machine(seed, col)
        if cat == "hive":
            return _block_hive(seed, col)
        if cat == "sapling":
            return _item_sprite(seed, "sapling", col)
        return _block_stone(seed, col)
    return _item_sprite(seed, cat, col)


def save_png(img: Image.Image, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path, format="PNG")


def title_case_id(name: str) -> str:
    return " ".join(w.capitalize() for w in name.replace("-", "_").split("_") if w)


def write_json(path: Path, data: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def write_cube_block_assets(mod_dir: Path, ns: str, name: str, *, color: tuple[int, int, int] | None = None, category: str | None = None) -> None:
    img = make_texture(ns, name, is_block=True, category=category, color=color)
    save_png(img, mod_dir / "assets" / ns / "textures" / "block" / f"{name}.png")
    write_json(
        mod_dir / "assets" / ns / "blockstates" / f"{name}.json",
        {"variants": {"": {"model": f"{ns}:block/{name}"}}},
    )
    write_json(
        mod_dir / "assets" / ns / "models" / "block" / f"{name}.json",
        {"parent": "minecraft:block/cube_all", "textures": {"all": f"{ns}:block/{name}"}},
    )
    write_json(
        mod_dir / "assets" / ns / "models" / "item" / f"{name}.json",
        {"parent": f"{ns}:block/{name}"},
    )
    write_json(
        mod_dir / "assets" / ns / "items" / f"{name}.json",
        {"model": {"type": "minecraft:model", "model": f"{ns}:block/{name}"}},
    )


def write_item_assets(mod_dir: Path, ns: str, name: str, *, color: tuple[int, int, int] | None = None, category: str | None = None) -> None:
    img = make_texture(ns, name, is_block=False, category=category, color=color)
    save_png(img, mod_dir / "assets" / ns / "textures" / "item" / f"{name}.png")
    write_json(
        mod_dir / "assets" / ns / "models" / "item" / f"{name}.json",
        {"parent": "minecraft:item/generated", "textures": {"layer0": f"{ns}:item/{name}"}},
    )
    write_json(
        mod_dir / "assets" / ns / "items" / f"{name}.json",
        {"model": {"type": "minecraft:model", "model": f"{ns}:item/{name}"}},
    )


def write_lang(mod_dir: Path, ns: str, block_ids: list[str], item_ids: list[str], tab_title: str | None = None) -> None:
    lang: dict[str, str] = {}
    if tab_title:
        lang[f"itemGroup.{ns}.{ns}"] = tab_title
        lang[f"itemGroup.{ns}"] = tab_title
    for b in sorted(set(block_ids)):
        lang[f"block.{ns}.{b}"] = title_case_id(b)
    for it in sorted(set(item_ids)):
        lang[f"item.{ns}.{it}"] = title_case_id(it)
    write_json(mod_dir / "assets" / ns / "lang" / "en_us.json", lang)


if __name__ == "__main__":
    # Self-test: generate a few sample sprites in memory and verify dimensions/RGBA.
    for mod, name, blk in [
        ("allthemodium", "allthemodium_ore", True),
        ("allthemodium", "allthemodium_ingot", False),
        ("alltheores", "vibranium_gear", False),
        ("aether", "holystone", True),
        ("dyenamics", "amber_wool", True),
        ("productivebees", "honeycomb_ghostly", False),
        ("productivetrees", "alder_planks", True),
        ("xycraft_machines", "extractor", True),
    ]:
        im = make_texture(mod, name, is_block=blk)
        assert im.size == (16, 16) and im.mode == "RGBA"
    print("cleanroom_art.py self-test OK (8/8 16x16 RGBA sprites)")
