#!/usr/bin/env python3
"""Generate 100% standalone clean-room assets & data for Dyenamics and Friends.

Asset policy: CLEAN_ROOM_ORIGINAL
- Zero `[[jar]]` dependencies; NEVER opens, reads, traces, or copies any upstream ARR jar.
- NEVER emits files under foreign compat namespaces (botanypots, luminax, etc.).
- Generates 100% clean-room 16x16 RGBA pixel-art PNGs (via `scaffold/cleanroom_art.py`),
  blockstates, models, MC 26.4.1 items/*.json, and complete lang/en_us.json covering all
  936 blocks and 18 standalone items across all 12 active compat modules.
- Reuses textures smartly across matching variants (botanypots waxed/unwaxed, regions_unexplored
  planks/stairs/slab, luminax bright/dim shapes, connectedglass block/pane) to keep the
  combined atlas compact (612 block PNGs + 18 item PNGs).
- Preserves clean-room self-contained recipes under mod/data/dyenamicsandfriends/recipe/
  and regenerates 936 loot tables + 19 minecraft tags without touching any upstream jar.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# 18 Dyenamics colors sourced directly from scaffold/cleanroom_art.py COLOR_PALETTE.
COLORS: list[str] = [
    "peach",
    "aquamarine",
    "fluorescent",
    "mint",
    "maroon",
    "bubblegum",
    "lavender",
    "persimmon",
    "cherenkov",
    "amber",
    "honey",
    "ultramarine",
    "spring_green",
    "rose",
    "navy",
    "icy_blue",
    "wine",
    "conifer",
]
COLOR_PALETTE: dict[str, tuple[int, int, int]] = {c: ca.COLOR_PALETTE[c] for c in COLORS}

BOTANY_VARIANTS = [
    "terracotta_botany_pot",
    "terracotta_hopper_botany_pot",
    "terracotta_waxed_botany_pot",
    "concrete_botany_pot",
    "concrete_hopper_botany_pot",
    "concrete_waxed_botany_pot",
    "glazed_terracotta_botany_pot",
    "glazed_terracotta_hopper_botany_pot",
    "glazed_terracotta_waxed_botany_pot",
]

CG_VARIANTS = [
    ("borderless_glass", "borderless_glass", False, False),
    ("borderless_glass_pane", "borderless_glass", False, True),
    ("clear_glass", "clear_glass", False, False),
    ("clear_glass_pane", "clear_glass", False, True),
    ("scratched_glass", "scratched_glass", False, False),
    ("scratched_glass_pane", "scratched_glass", False, True),
    ("tinted_borderless_glass", "tinted_borderless_glass", True, False),
]

CFB_VARIANTS = [
    "oven",
    "fridge",
    "connector",
    "kitchen_floor",
    "cooking_table",
    "counter",
    "cabinet",
    "sink",
]

PMW_VARIANTS = [
    "foundry_controller",
    "foundry_drain",
    "foundry_tank",
    "foundry_capacitor",
    "foundry_window",
    "fire_bricks",
]

LUMINAX_SHAPES = [
    "luminax_block",
    "luminax_stairs",
    "luminax_slab",
    "luminax_wall",
    "luminax_pressure_plate",
    "luminax_button",
]


def tag_payload(ids: list[str]) -> dict:
    return {
        "replace": False,
        "values": [{"id": i, "required": False} for i in sorted(ids)],
    }


# ---------------------------------------------------------------------------
# Clean-room 16x16 RGBA pixel-art generators (via scaffold/cleanroom_art.py)
# ---------------------------------------------------------------------------

def write_rgba_png(path: Path, pixels: list[list[tuple[int, int, int, int]]]) -> None:
    h = len(pixels)
    w = len(pixels[0])
    img = Image.new("RGBA", (w, h))
    flat = [p for row in pixels for p in row]
    img.putdata(flat)
    ca.save_png(img, path)


def make_create_seat_top(rgb: tuple[int, int, int], seed: bytes) -> Image.Image:
    """Tufted fabric cushion top for Create seats."""
    img = ca._block_wool(seed, rgb)
    px = img.load()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[x, y] = ca._tint(rgb, 0.72)
            elif x in (1, 14) or y in (1, 14):
                px[x, y] = ca._tint(rgb, 1.12)
            elif (x, y) in ((4, 4), (11, 4), (4, 11), (11, 11)):
                px[x, y] = ca._tint(rgb, 0.56)
            elif x in (7, 8) or y in (7, 8):
                px[x, y] = ca._tint(rgb, 0.88)
    return img


def make_create_seat_side(rgb: tuple[int, int, int], seed: bytes) -> Image.Image:
    """Fabric cushion over warm wooden frame for Create seat sides."""
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    wood = (146, 108, 66)
    for y in range(16):
        for x in range(16):
            n = (ca._noise(seed, x, y) - 0.5) * 0.10
            if y < 6:
                weave = 0.06 if ((x + y) % 2 == 0) else -0.05
                mul = 0.96 + weave + n
                if y == 5 or x in (0, 15):
                    mul *= 0.78
                px[x, y] = ca._tint(rgb, mul)
            else:
                grain = 0.06 if (y % 3 == 0) else -0.03
                mul = 0.94 + grain + n
                if y == 6 or y == 15 or x in (0, 15):
                    mul *= 0.68
                px[x, y] = ca._tint(wood, mul)
    return img


def make_create_sail(rgb: tuple[int, int, int], seed: bytes) -> Image.Image:
    """Framed windmill sail canvas."""
    img = ca._block_wool(seed, rgb)
    px = img.load()
    wood = (138, 102, 62)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[x, y] = ca._tint(wood, 0.78)
            elif x in (1, 14) or y in (1, 14):
                px[x, y] = ca._tint(wood, 1.04)
            elif x in (7, 8) or y in (7, 8):
                px[x, y] = ca._tint(wood, 0.90)
    return img


def make_elevator(rgb: tuple[int, int, int], seed: bytes) -> Image.Image:
    """Sleek bordered elevator pad with subtle crisp center diamond/chevron."""
    img = ca._block_wool(seed, rgb)
    px = img.load()
    hi = ca._tint(rgb, 1.28, 22)
    dk = ca._tint(rgb, 0.56)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[x, y] = dk
            elif x in (1, 14) or y in (1, 14):
                px[x, y] = hi if (x == 1 or y == 1) else ca._tint(rgb, 0.78)
            elif abs(x - 7.5) + abs(y - 7.5) in (3.0, 4.0):
                px[x, y] = hi
            elif (x, y) in ((7, 7), (8, 7), (7, 8), (8, 8)):
                px[x, y] = dk
    return img


def make_hc_cushion(rgb: tuple[int, int, int], seed: bytes) -> Image.Image:
    """Soft tufted pillow cushion with stitched border & button tufts."""
    img = ca._block_wool(seed, rgb)
    px = img.load()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[x, y] = ca._tint(rgb, 0.68)
            elif (x in (2, 13) and y % 2 == 0) or (y in (2, 13) and x % 2 == 0):
                px[x, y] = ca._tint(rgb, 1.22, 16)
            elif (x, y) in ((5, 5), (10, 5), (5, 10), (10, 10)):
                px[x, y] = ca._tint(rgb, 0.60)
    return img


def make_hc_sheet_item(rgb: tuple[int, int, int]) -> Image.Image:
    """Folded dyed cloth sheet item sprite."""
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    ol = ca._outline(rgb)
    hi = ca._tint(rgb, 1.24, 16)
    mid = ca._tint(rgb, 1.0)
    sh = ca._tint(rgb, 0.74)
    d.rectangle([2, 4, 13, 12], fill=ol)
    d.rectangle([3, 5, 12, 11], fill=mid)
    d.rectangle([3, 5, 12, 6], fill=hi)
    d.rectangle([3, 9, 12, 9], fill=sh)
    d.rectangle([3, 10, 12, 11], fill=ca._tint(rgb, 0.86))
    return img


def make_petrified_honey(rgb: tuple[int, int, int], seed: bytes) -> Image.Image:
    """Hexagonal crystallized honeycomb stone block."""
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    ridge = ca._tint(rgb, 0.68)
    hi = ca._tint(rgb, 1.24, 14)
    for y in range(16):
        for x in range(16):
            row = y // 4
            ox = 0 if row % 2 == 0 else 2
            cx = (x + ox) % 4
            cy = y % 4
            n = (ca._noise(seed, x, y) - 0.5) * 0.12
            if cy == 0 or cx == 0:
                px[x, y] = ridge
            elif cy == 1 and cx == 1:
                px[x, y] = hi
            else:
                px[x, y] = ca._tint(rgb, 0.96 + n)
    return img


def bs_axis(model: str) -> dict:
    return {
        "variants": {
            "axis=x": {"model": model, "x": 90, "y": 90},
            "axis=y": {"model": model},
            "axis=z": {"model": model, "x": 90},
        }
    }


def shade(rgb: tuple[int, int, int], factor: float, alpha: int = 255) -> tuple[int, int, int, int]:
    return (
        max(0, min(255, int(round(rgb[0] * factor)))),
        max(0, min(255, int(round(rgb[1] * factor)))),
        max(0, min(255, int(round(rgb[2] * factor)))),
        alpha,
    )


def mix(a: tuple[int, int, int], b: tuple[int, int, int], t: float, alpha: int = 255) -> tuple[int, int, int, int]:
    return (
        int(round(a[0] * (1 - t) + b[0] * t)),
        int(round(a[1] * (1 - t) + b[1] * t)),
        int(round(a[2] * (1 - t) + b[2] * t)),
        alpha,
    )


def make_wool_pad(rgb: tuple[int, int, int]) -> list[list[tuple[int, int, int, int]]]:
    px = []
    for y in range(16):
        row = []
        for x in range(16):
            weave = 0.94 + (((x * 3 + y * 5) % 4) * 0.03)
            if x == 0 or y == 0 or x == 15 or y == 15:
                weave *= 0.88
            row.append(shade(rgb, weave))
        px.append(row)
    return px


def make_pot_side(rgb: tuple[int, int, int], kind: str, waxed: bool) -> list[list[tuple[int, int, int, int]]]:
    px = []
    for y in range(16):
        row = []
        for x in range(16):
            border = y < 3
            noise = 0.95 + (((x * 7 + y * 11) % 5) * 0.025)
            if kind == "concrete":
                noise = 0.92 + (((x * 13 + y * 3) % 3) * 0.03)
            elif kind == "glazed":
                pat = 1.12 if ((x + y) % 4 == 0 or (x - y) % 4 == 0) else 0.86
                noise *= pat
            f = (1.10 if border else 0.94) * noise
            c = shade(rgb, f)
            if waxed and y in (3, 4) and x % 3 == 1:
                c = mix(rgb, (255, 240, 190), 0.35)
            row.append(c)
        px.append(row)
    return px


def make_pot_top(rgb: tuple[int, int, int], hopper: bool) -> list[list[tuple[int, int, int, int]]]:
    soil = (92, 62, 40)
    iron = (115, 118, 124)
    px = []
    for y in range(16):
        row = []
        for x in range(16):
            if x < 2 or x >= 14 or y < 2 or y >= 14:
                row.append(shade(rgb, 1.05 if (x + y) % 2 == 0 else 0.95))
            elif hopper and 5 <= x <= 10 and 5 <= y <= 10:
                row.append(shade(iron, 0.72 if (6 <= x <= 9 and 6 <= y <= 9) else 1.05))
            else:
                n = 0.90 + (((x * 5 + y * 9) % 4) * 0.06)
                row.append(shade(soil, n))
        px.append(row)
    return px


def make_glass(rgb: tuple[int, int, int], style: str) -> list[list[tuple[int, int, int, int]]]:
    px = []
    for y in range(16):
        row = []
        for x in range(16):
            edge = x == 0 or y == 0 or x == 15 or y == 15
            if style == "tinted":
                if edge:
                    row.append(shade(rgb, 0.45, 235))
                else:
                    row.append(shade(rgb, 0.62, 200))
            elif style == "borderless":
                row.append(shade(rgb, 1.02, 118))
            elif style == "clear":
                if edge:
                    row.append(mix(rgb, (255, 255, 255), 0.25, 210))
                else:
                    row.append(shade(rgb, 1.05, 88))
            else:  # scratched
                glint = (x + y) in (5, 6, 11, 21) and 2 <= x <= 13 and 2 <= y <= 13
                if edge:
                    row.append(mix(rgb, (255, 255, 255), 0.25, 215))
                elif glint:
                    row.append(mix(rgb, (255, 255, 255), 0.65, 195))
                else:
                    row.append(shade(rgb, 1.00, 108))
        px.append(row)
    return px


def make_luminax(rgb: tuple[int, int, int], bright: bool) -> list[list[tuple[int, int, int, int]]]:
    px = []
    for y in range(16):
        row = []
        for x in range(16):
            edge = x == 0 or y == 0 or x == 15 or y == 15
            inner = x == 1 or y == 1 or x == 14 or y == 14
            if bright:
                if edge:
                    row.append(shade(rgb, 0.88))
                elif inner:
                    row.append(mix(rgb, (255, 255, 255), 0.48))
                else:
                    row.append(mix(rgb, (255, 255, 255), 0.22 + (((x ^ y) & 1) * 0.06)))
            else:
                if edge:
                    row.append(shade(rgb, 0.58))
                elif inner:
                    row.append(shade(rgb, 0.72))
                else:
                    row.append(shade(rgb, 0.66 + (((x ^ y) & 1) * 0.04)))
        px.append(row)
    return px


def make_cfb_texture(rgb: tuple[int, int, int], variant: str) -> list[list[tuple[int, int, int, int]]]:
    metal = (185, 190, 198)
    dark = (45, 48, 54)
    tile = (232, 232, 228)
    px = []
    for y in range(16):
        row = []
        for x in range(16):
            edge = x == 0 or y == 0 or x == 15 or y == 15
            if variant == "kitchen_floor":
                checker = ((x // 8) + (y // 8)) % 2 == 0
                c = shade(rgb, 1.0 if checker else 0.78)
                if x % 8 == 0 or y % 8 == 0:
                    c = shade(rgb, 0.58)
                row.append(c)
            elif variant == "oven":
                if y < 3:
                    row.append(shade(rgb, 0.92) if x % 4 != 2 else shade(dark, 1.2))
                elif 5 <= y <= 13 and 2 <= x <= 13:
                    row.append(shade(dark, 1.1 if (x + y) % 3 == 0 else 0.85))
                else:
                    row.append(shade(rgb, 0.96 if not edge else 0.75))
            elif variant == "fridge":
                if edge or y == 6:
                    row.append(shade(rgb, 0.74))
                elif x == 12 and (3 <= y <= 5 or 8 <= y <= 12):
                    row.append(shade(metal, 1.05))
                else:
                    row.append(mix(rgb, (245, 245, 245), 0.15))
            elif variant == "sink":
                if 2 <= x <= 13 and 2 <= y <= 13 and not (y > 11):
                    row.append(mix((70, 150, 220), rgb, 0.22))
                elif 6 <= x <= 9 and y <= 2:
                    row.append(shade(metal, 1.0))
                else:
                    row.append(shade(rgb, 0.94 if not edge else 0.76))
            elif variant == "cabinet":
                if edge or x in (7, 8):
                    row.append(shade(rgb, 0.68))
                elif y in (8, 9) and x in (5, 10):
                    row.append(shade(metal, 1.0))
                else:
                    row.append(shade(rgb, 0.96))
            elif variant == "cooking_table":
                if y < 4:
                    row.append(shade(tile, 0.96 if (x % 4 != 0) else 0.85))
                elif edge:
                    row.append(shade(rgb, 0.72))
                else:
                    row.append(shade(rgb, 0.95))
            elif variant == "counter":
                if y < 3:
                    row.append(shade(tile, 0.98))
                elif edge or y == 9:
                    row.append(shade(rgb, 0.72))
                else:
                    row.append(shade(rgb, 0.96))
            else:  # connector
                row.append(shade(rgb, 0.82 if edge else 0.96))
        px.append(row)
    return px


def make_pmw_texture(rgb: tuple[int, int, int], variant: str) -> list[list[tuple[int, int, int, int]]]:
    dark = (38, 34, 42)
    amber = (230, 145, 45)
    px = []
    for y in range(16):
        row = []
        for x in range(16):
            mortar = (y % 4 == 0) or ((x + (0 if (y // 4) % 2 == 0 else 4)) % 8 == 0)
            if variant == "foundry_window":
                edge = x < 2 or y < 2 or x >= 14 or y >= 14
                row.append(shade(rgb, 0.65, 255) if edge else mix(rgb, (210, 230, 240), 0.35, 110))
            elif variant == "fire_bricks":
                row.append(shade(dark, 1.2) if mortar else shade(rgb, 0.76 + (((x * 3 + y * 7) % 3) * 0.08)))
            elif variant == "foundry_controller":
                if 4 <= x <= 11 and 5 <= y <= 12:
                    row.append(shade(amber if (6 <= x <= 9 and 7 <= y <= 10) else dark, 1.0))
                else:
                    row.append(shade(dark, 1.15) if mortar else shade(rgb, 0.78))
            elif variant == "foundry_drain":
                if 3 <= x <= 12 and 3 <= y <= 12:
                    dist = max(abs(x - 7.5), abs(y - 7.5))
                    row.append(shade(dark, 0.75 if dist < 3.5 else 1.25))
                else:
                    row.append(shade(rgb, 0.76))
            elif variant == "foundry_tank":
                if 3 <= x <= 12 and 2 <= y <= 13:
                    row.append(mix((140, 165, 185), rgb, 0.30, 210))
                else:
                    row.append(shade(rgb, 0.74))
            else:  # foundry_capacitor
                if x in (4, 5, 10, 11) and 3 <= y <= 12:
                    row.append(shade(amber, 0.95 if y % 2 == 0 else 0.78))
                else:
                    row.append(shade(dark, 1.15) if mortar else shade(rgb, 0.72))
        px.append(row)
    return px


# ---------------------------------------------------------------------------
# Blockstate builders matching Horizon vanilla template properties
# ---------------------------------------------------------------------------

def bs_simple(model: str) -> dict:
    return {"variants": {"": {"model": model}}}


def bs_slab(bottom: str, top: str, double: str) -> dict:
    return {
        "variants": {
            "type=bottom": {"model": bottom},
            "type=top": {"model": top},
            "type=double": {"model": double},
        }
    }


def bs_stairs(straight: str, inner: str, outer: str) -> dict:
    variants: dict[str, dict] = {}
    for half in ("bottom", "top"):
        x_rot = 180 if half == "top" else 0
        for facing, base_y in (("east", 0), ("south", 90), ("west", 180), ("north", 270)):
            # Straight
            spec: dict = {"model": straight}
            if x_rot:
                spec["x"] = x_rot
                spec["uvlock"] = True
            if base_y:
                spec["y"] = base_y
                spec["uvlock"] = True
            variants[f"facing={facing},half={half},shape=straight"] = spec
            # Outer/inner offsets match vanilla MC blockstates
            for shape, mdl, y_off in (
                ("outer_right", outer, 0 if half == "bottom" else 90),
                ("outer_left", outer, 270 if half == "bottom" else 0),
                ("inner_right", inner, 0 if half == "bottom" else 90),
                ("inner_left", inner, 270 if half == "bottom" else 0),
            ):
                s2: dict = {"model": mdl}
                if x_rot:
                    s2["x"] = x_rot
                y = (base_y + y_off) % 360
                if y:
                    s2["y"] = y
                if x_rot or y:
                    s2["uvlock"] = True
                variants[f"facing={facing},half={half},shape={shape}"] = s2
    return {"variants": variants}


def bs_wall(post: str, side: str, side_tall: str) -> dict:
    return {
        "multipart": [
            {"when": {"up": "true"}, "apply": {"model": post}},
            {"when": {"north": "low"}, "apply": {"model": side, "uvlock": True}},
            {"when": {"east": "low"}, "apply": {"model": side, "y": 90, "uvlock": True}},
            {"when": {"south": "low"}, "apply": {"model": side, "y": 180, "uvlock": True}},
            {"when": {"west": "low"}, "apply": {"model": side, "y": 270, "uvlock": True}},
            {"when": {"north": "tall"}, "apply": {"model": side_tall, "uvlock": True}},
            {"when": {"east": "tall"}, "apply": {"model": side_tall, "y": 90, "uvlock": True}},
            {"when": {"south": "tall"}, "apply": {"model": side_tall, "y": 180, "uvlock": True}},
            {"when": {"west": "tall"}, "apply": {"model": side_tall, "y": 270, "uvlock": True}},
        ]
    }


def bs_pressure_plate(up: str, down: str) -> dict:
    return {
        "variants": {
            "powered=false": {"model": up},
            "powered=true": {"model": down},
        }
    }


def bs_button(normal: str, pressed: str) -> dict:
    variants: dict[str, dict] = {}
    face_x = {"floor": 0, "wall": 90, "ceiling": 180}
    facing_y = {"north": 0, "east": 90, "south": 180, "west": 270}
    for face, x_rot in face_x.items():
        for facing, y_rot in facing_y.items():
            for powered in ("false", "true"):
                spec: dict = {"model": pressed if powered == "true" else normal}
                if x_rot:
                    spec["x"] = x_rot
                y = (y_rot + 180) % 360 if face == "ceiling" else y_rot
                if y:
                    spec["y"] = y
                if face == "wall":
                    spec["uvlock"] = True
                variants[f"face={face},facing={facing},powered={powered}"] = spec
    return {"variants": variants}


def bs_pane(post: str, side: str, side_alt: str, noside: str, noside_alt: str) -> dict:
    return {
        "multipart": [
            {"apply": {"model": post}},
            {"when": {"north": "true"}, "apply": {"model": side}},
            {"when": {"east": "true"}, "apply": {"model": side, "y": 90}},
            {"when": {"south": "true"}, "apply": {"model": side_alt}},
            {"when": {"west": "true"}, "apply": {"model": side_alt, "y": 90}},
            {"when": {"north": "false"}, "apply": {"model": noside}},
            {"when": {"east": "false"}, "apply": {"model": noside_alt}},
            {"when": {"south": "false"}, "apply": {"model": noside_alt, "y": 90}},
            {"when": {"west": "false"}, "apply": {"model": noside, "y": 270}},
        ]
    }


def item_def(model_ref: str) -> dict:
    return {"model": {"type": "minecraft:model", "model": model_ref}}


# ---------------------------------------------------------------------------
# Clean-room MC 26.4.1 recipe converter (strictly self-contained recipes)
# ---------------------------------------------------------------------------

def convert_self_only_recipe(raw: dict) -> dict | None:
    rtype = raw.get("type", "")
    if rtype not in ("minecraft:crafting_shaped", "crafting_shaped", "minecraft:crafting_shapeless", "crafting_shapeless"):
        return None
    if rtype == "crafting_shaped":
        rtype = "minecraft:crafting_shaped"
    elif rtype == "crafting_shapeless":
        rtype = "minecraft:crafting_shapeless"

    def is_allowed(ref: str) -> bool:
        return ref.startswith(("minecraft:", "dyenamicsandfriends:"))

    res = raw.get("result")
    if not isinstance(res, dict) or not isinstance(res.get("id"), str) or not is_allowed(res["id"]):
        return None
    out_result: dict = {"id": res["id"]}
    if res.get("count", 1) != 1:
        out_result["count"] = int(res["count"])

    if rtype == "minecraft:crafting_shaped":
        pattern = raw.get("pattern")
        key = raw.get("key")
        if not isinstance(pattern, list) or not isinstance(key, dict):
            return None
        new_key: dict[str, str] = {}
        for k, v in key.items():
            if isinstance(v, dict) and isinstance(v.get("item"), str) and is_allowed(v["item"]):
                new_key[k] = v["item"]
            elif isinstance(v, dict) and isinstance(v.get("tag"), str) and is_allowed(v["tag"]):
                new_key[k] = "#" + v["tag"]
            elif isinstance(v, str) and is_allowed(v.lstrip("#")):
                new_key[k] = v
            else:
                return None
        out = {"type": rtype, "pattern": pattern, "key": new_key, "result": out_result}
    else:
        ings = raw.get("ingredients")
        if not isinstance(ings, list):
            return None
        new_ings: list[str] = []
        for v in ings:
            if isinstance(v, dict) and isinstance(v.get("item"), str) and is_allowed(v["item"]):
                new_ings.append(v["item"])
            elif isinstance(v, dict) and isinstance(v.get("tag"), str) and is_allowed(v["tag"]):
                new_ings.append("#" + v["tag"])
            elif isinstance(v, str) and is_allowed(v.lstrip("#")):
                new_ings.append(v)
            else:
                return None
        out = {"type": rtype, "ingredients": new_ings, "result": out_result}

    if isinstance(raw.get("group"), str):
        out["group"] = raw["group"]
    if isinstance(raw.get("category"), str):
        out["category"] = raw["category"]
    return out


# ---------------------------------------------------------------------------
# Main builders
# ---------------------------------------------------------------------------

def build_all_block_ids() -> list[str]:
    ids: list[str] = []
    for c in COLORS:
        for v in BOTANY_VARIANTS:
            ids.append(f"dyenamicsandfriends:botanypots_{c}_{v}")
        ids.append(f"dyenamicsandfriends:comforts_{c}_hammock")
        ids.append(f"dyenamicsandfriends:comforts_{c}_sleeping_bag")
        for _, gtype, _, is_pane in CG_VARIANTS:
            ids.append(f"dyenamicsandfriends:connectedglass_{gtype}_{c}" + ("_pane" if is_pane else ""))
        for v in CFB_VARIANTS:
            ids.append(f"dyenamicsandfriends:cookingforblockheads_{c}_{v}")
        ids.append(f"dyenamicsandfriends:create_{c}_seat")
        ids.append(f"dyenamicsandfriends:create_{c}_sail")
        ids.append(f"dyenamicsandfriends:elevatorid_{c}_elevator")
        ids.append(f"dyenamicsandfriends:handcrafted_{c}_cushion")
        for v in LUMINAX_SHAPES:
            ids.append(f"dyenamicsandfriends:luminax_{c}_{v}")
            ids.append(f"dyenamicsandfriends:luminax_dim_{c}_{v}")
        ids.append(f"dyenamicsandfriends:productivebees_{c}_petrified_honey")
        for v in PMW_VARIANTS:
            ids.append(f"dyenamicsandfriends:productivemetalworks_{c}_{v}")
        ids.append(f"dyenamicsandfriends:regions_unexplored_{c}_painted_planks")
        ids.append(f"dyenamicsandfriends:regions_unexplored_{c}_painted_stairs")
        ids.append(f"dyenamicsandfriends:regions_unexplored_{c}_painted_slab")
    return ids


def generate_clean_room_data() -> dict[str, int]:
    data_dir = MOD_DIR / "data"
    recipe_dir = data_dir / "dyenamicsandfriends" / "recipe"
    existing_recipes = len(list(recipe_dir.glob("*.json"))) if recipe_dir.is_dir() else 0

    # 1. Clean-room blue + yellow -> 2x green dye shapeless recipe (26.4.1 format)
    # Existing clean-room self-contained recipes under recipe_dir are preserved without
    # ever opening any upstream jar.
    cc.write_json(
        recipe_dir / "green_dye.json",
        {
            "type": "minecraft:crafting_shapeless",
            "group": "green_dye",
            "ingredients": ["minecraft:blue_dye", "minecraft:yellow_dye"],
            "result": {"id": "minecraft:green_dye", "count": 2},
        },
    )
    recipe_count = max(1, len(list(recipe_dir.glob("*.json"))))
    if existing_recipes == 0:
        print("[WARN] No pre-existing self-contained recipes found; emitted green_dye.json only")

    # 2. Clean-room MC 26.4.1 self-drop loot tables for all 936 blocks
    loot_dir = data_dir / "dyenamicsandfriends" / "loot_table" / "blocks"
    if loot_dir.exists():
        shutil.rmtree(loot_dir)
    all_ids = build_all_block_ids()
    for full_id in all_ids:
        _, path = full_id.split(":", 1)
        cc.write_json(
            loot_dir / f"{path}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": full_id}],
                    }
                ],
                "random_sequence": f"dyenamicsandfriends:blocks/{path}",
            },
        )

    # 4. Clean-room minecraft tags (all required: false)
    pickaxe: list[str] = []
    axe: list[str] = []
    stairs: list[str] = []
    slabs: list[str] = []
    walls: list[str] = []
    impermeable: list[str] = []
    planks: list[str] = []
    wooden_slabs: list[str] = []
    wooden_stairs: list[str] = []
    buttons: list[str] = []
    pressure_plates: list[str] = []

    for c in COLORS:
        for v in BOTANY_VARIANTS:
            pickaxe.append(f"dyenamicsandfriends:botanypots_{c}_{v}")
        for _, gtype, _, is_pane in CG_VARIANTS:
            if not is_pane:
                impermeable.append(f"dyenamicsandfriends:connectedglass_{gtype}_{c}")
        for v in CFB_VARIANTS:
            pickaxe.append(f"dyenamicsandfriends:cookingforblockheads_{c}_{v}")
        for v in PMW_VARIANTS:
            pickaxe.append(f"dyenamicsandfriends:productivemetalworks_{c}_{v}")
        pickaxe.append(f"dyenamicsandfriends:productivebees_{c}_petrified_honey")

        for v in LUMINAX_SHAPES:
            bright = f"dyenamicsandfriends:luminax_{c}_{v}"
            dim = f"dyenamicsandfriends:luminax_dim_{c}_{v}"
            pickaxe.extend([bright, dim])
            if v == "luminax_stairs":
                stairs.extend([bright, dim])
            elif v == "luminax_slab":
                slabs.extend([bright, dim])
            elif v == "luminax_wall":
                walls.extend([bright, dim])
            elif v == "luminax_button":
                buttons.extend([bright, dim])
            elif v == "luminax_pressure_plate":
                pressure_plates.extend([bright, dim])

        axe.append(f"dyenamicsandfriends:create_{c}_seat")
        axe.append(f"dyenamicsandfriends:create_{c}_sail")

        pl = f"dyenamicsandfriends:regions_unexplored_{c}_painted_planks"
        ps = f"dyenamicsandfriends:regions_unexplored_{c}_painted_stairs"
        psl = f"dyenamicsandfriends:regions_unexplored_{c}_painted_slab"
        axe.extend([pl, ps, psl])
        planks.append(pl)
        wooden_stairs.append(ps)
        wooden_slabs.append(psl)
        stairs.append(ps)
        slabs.append(psl)

    tags_root = data_dir / "minecraft" / "tags"
    cc.write_json(tags_root / "block" / "mineable" / "pickaxe.json", tag_payload(pickaxe))
    cc.write_json(tags_root / "block" / "mineable" / "axe.json", tag_payload(axe))
    cc.write_json(tags_root / "block" / "stairs.json", tag_payload(stairs))
    cc.write_json(tags_root / "block" / "slabs.json", tag_payload(slabs))
    cc.write_json(tags_root / "block" / "walls.json", tag_payload(walls))
    cc.write_json(tags_root / "block" / "impermeable.json", tag_payload(impermeable))
    cc.write_json(tags_root / "block" / "planks.json", tag_payload(planks))
    cc.write_json(tags_root / "block" / "wooden_stairs.json", tag_payload(wooden_stairs))
    cc.write_json(tags_root / "block" / "wooden_slabs.json", tag_payload(wooden_slabs))
    cc.write_json(tags_root / "block" / "buttons.json", tag_payload(buttons))
    cc.write_json(tags_root / "block" / "pressure_plates.json", tag_payload(pressure_plates))

    cc.write_json(tags_root / "item" / "stairs.json", tag_payload(stairs))
    cc.write_json(tags_root / "item" / "slabs.json", tag_payload(slabs))
    cc.write_json(tags_root / "item" / "walls.json", tag_payload(walls))
    cc.write_json(tags_root / "item" / "planks.json", tag_payload(planks))
    cc.write_json(tags_root / "item" / "wooden_stairs.json", tag_payload(wooden_stairs))
    cc.write_json(tags_root / "item" / "wooden_slabs.json", tag_payload(wooden_slabs))
    cc.write_json(tags_root / "item" / "buttons.json", tag_payload(buttons))
    cc.write_json(tags_root / "item" / "pressure_plates.json", tag_payload(pressure_plates))

    return {
        "recipes": recipe_count,
        "loot_tables": len(all_ids),
        "minecraft_tags": 19,
        "pickaxe": len(pickaxe),
        "axe": len(axe),
        "impermeable": len(impermeable),
    }


def generate_clean_room_assets() -> dict[str, int]:
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)

    df_root = assets_dir / "dyenamicsandfriends"
    bs_dir = df_root / "blockstates"
    mb_dir = df_root / "models" / "block" / "cr"
    mi_dir = df_root / "models" / "item"
    it_dir = df_root / "items"
    tx_dir = df_root / "textures" / "block"
    itx_dir = df_root / "textures" / "item"

    tex_count = 0
    item_tex_count = 0
    bs_count = 0
    model_count = 0
    item_def_count = 0
    lang: dict[str, str] = {
        "itemGroup.dyenamicsandfriends": "Dyenamics and Friends",
        "itemGroup.dyenamicsandfriends.dyenamicsandfriends": "Dyenamics and Friends",
    }

    def emit_tex(name: str, pixels: list[list[tuple[int, int, int, int]]]) -> str:
        nonlocal tex_count
        write_rgba_png(tx_dir / f"{name}.png", pixels)
        tex_count += 1
        return f"dyenamicsandfriends:block/{name}"

    def emit_img(name: str, img: Image.Image) -> str:
        nonlocal tex_count
        ca.save_png(img, tx_dir / f"{name}.png")
        tex_count += 1
        return f"dyenamicsandfriends:block/{name}"

    def emit_item_img(name: str, img: Image.Image) -> str:
        nonlocal item_tex_count
        ca.save_png(img, itx_dir / f"{name}.png")
        item_tex_count += 1
        return f"dyenamicsandfriends:item/{name}"

    def emit_bs(block_path: str, payload: dict) -> None:
        nonlocal bs_count
        cc.write_json(bs_dir / f"{block_path}.json", payload)
        lang[f"block.dyenamicsandfriends.{block_path}"] = ca.title_case_id(block_path)
        bs_count += 1

    def emit_mb(name: str, payload: dict) -> str:
        nonlocal model_count
        cc.write_json(mb_dir / f"{name}.json", payload)
        model_count += 1
        return f"dyenamicsandfriends:block/cr/{name}"

    def emit_mi(name: str, payload: dict) -> str:
        nonlocal model_count
        cc.write_json(mi_dir / f"{name}.json", payload)
        model_count += 1
        return f"dyenamicsandfriends:item/{name}"

    def emit_item(item_path: str, model_ref: str, *, is_standalone_item: bool = False) -> None:
        nonlocal item_def_count
        cc.write_json(it_dir / f"{item_path}.json", item_def(model_ref))
        if is_standalone_item:
            lang[f"item.dyenamicsandfriends.{item_path}"] = ca.title_case_id(item_path)
        item_def_count += 1

    for c in COLORS:
        rgb = COLOR_PALETTE[c]

        # --- 1. Botany Pots (162 blocks; waxed shares base side texture -> 90 PNGs total) ---
        pot_top_norm = emit_tex(f"cr_bp_top_{c}", make_pot_top(rgb, False))
        pot_top_hop = emit_tex(f"cr_bp_top_hopper_{c}", make_pot_top(rgb, True))
        side_cache = {
            "terracotta": emit_tex(f"cr_bp_tc_{c}", make_pot_side(rgb, "terracotta", False)),
            "concrete": emit_tex(f"cr_bp_cc_{c}", make_pot_side(rgb, "concrete", False)),
            "glazed_terracotta": emit_tex(f"cr_bp_gt_{c}", make_pot_side(rgb, "glazed", False)),
        }
        for v in BOTANY_VARIANTS:
            base = "glazed_terracotta" if v.startswith("glazed_terracotta") else ("concrete" if v.startswith("concrete") else "terracotta")
            hopper = "_hopper_" in v
            stex = side_cache[base]
            ttex = pot_top_hop if hopper else pot_top_norm
            bpath = f"botanypots_{c}_{v}"
            mref = emit_mb(
                bpath,
                {
                    "textures": {"side": stex, "top": ttex, "particle": stex},
                    "elements": [
                        {
                            "from": [2, 0, 2],
                            "to": [14, 10, 14],
                            "faces": {
                                "down": {"texture": "#side", "cullface": "down"},
                                "up": {"texture": "#top"},
                                "north": {"texture": "#side"},
                                "south": {"texture": "#side"},
                                "west": {"texture": "#side"},
                                "east": {"texture": "#side"},
                            },
                        },
                        {
                            "from": [1, 10, 1],
                            "to": [15, 13, 15],
                            "faces": {
                                "down": {"texture": "#side"},
                                "up": {"texture": "#top"},
                                "north": {"texture": "#side"},
                                "south": {"texture": "#side"},
                                "west": {"texture": "#side"},
                                "east": {"texture": "#side"},
                            },
                        },
                    ],
                },
            )
            emit_bs(bpath, bs_simple(mref))
            emit_item(bpath, mref)

        # --- 2. Comforts (36 blocks; 100% clean-room pad model & item def) ---
        wool_tex = emit_tex(f"cr_wool_{c}", make_wool_pad(rgb))
        for kind, h in (("hammock", 2), ("sleeping_bag", 2)):
            bpath = f"comforts_{c}_{kind}"
            mref = emit_mb(
                bpath,
                {
                    "textures": {"all": wool_tex, "particle": wool_tex},
                    "elements": [
                        {
                            "from": [0, 0, 0],
                            "to": [16, h, 16],
                            "faces": {
                                "down": {"texture": "#all", "cullface": "down"},
                                "up": {"texture": "#all"},
                                "north": {"texture": "#all"},
                                "south": {"texture": "#all"},
                                "west": {"texture": "#all"},
                                "east": {"texture": "#all"},
                            },
                        }
                    ],
                },
            )
            emit_bs(bpath, bs_simple(mref))
            emit_item(bpath, mref)

        # --- 3. Connected Glass (126 blocks; 72 PNGs) ---
        cg_tex = {
            "borderless_glass": emit_tex(f"cr_cg_borderless_{c}", make_glass(rgb, "borderless")),
            "clear_glass": emit_tex(f"cr_cg_clear_{c}", make_glass(rgb, "clear")),
            "scratched_glass": emit_tex(f"cr_cg_scratched_{c}", make_glass(rgb, "scratched")),
            "tinted_borderless_glass": emit_tex(f"cr_cg_tinted_{c}", make_glass(rgb, "tinted")),
        }
        for _, gtype, _, is_pane in CG_VARIANTS:
            tex = cg_tex[gtype]
            if not is_pane:
                bpath = f"connectedglass_{gtype}_{c}"
                mref = emit_mb(bpath, {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
                emit_bs(bpath, bs_simple(mref))
                emit_item(bpath, mref)
            else:
                bpath = f"connectedglass_{gtype}_{c}_pane"
                pane_tex = {"pane": tex, "edge": tex}
                m_post = emit_mb(f"{bpath}_post", {"parent": "minecraft:block/template_glass_pane_post", "textures": pane_tex})
                m_side = emit_mb(f"{bpath}_side", {"parent": "minecraft:block/template_glass_pane_side", "textures": pane_tex})
                m_side_alt = emit_mb(f"{bpath}_side_alt", {"parent": "minecraft:block/template_glass_pane_side_alt", "textures": pane_tex})
                m_noside = emit_mb(f"{bpath}_noside", {"parent": "minecraft:block/template_glass_pane_noside", "textures": {"pane": tex}})
                m_noside_alt = emit_mb(f"{bpath}_noside_alt", {"parent": "minecraft:block/template_glass_pane_noside_alt", "textures": {"pane": tex}})
                emit_bs(bpath, bs_pane(m_post, m_side, m_side_alt, m_noside, m_noside_alt))
                im_ref = emit_mi(bpath, {"parent": "minecraft:item/generated", "textures": {"layer0": tex}})
                emit_item(bpath, im_ref)

        # --- 4. Cooking for Blockheads (144 blocks; 162 PNGs) ---
        cfb_top = emit_tex(f"cr_cfb_top_{c}", make_cfb_texture(rgb, "connector"))
        for v in CFB_VARIANTS:
            ftex = emit_tex(f"cr_cfb_{v}_{c}", make_cfb_texture(rgb, v))
            bpath = f"cookingforblockheads_{c}_{v}"
            if v == "kitchen_floor":
                mref = emit_mb(bpath, {"parent": "minecraft:block/cube_all", "textures": {"all": ftex}})
            else:
                mref = emit_mb(
                    bpath,
                    {
                        "parent": "minecraft:block/cube_bottom_top",
                        "textures": {"bottom": cfb_top, "top": ftex if v in ("sink", "cooking_table", "counter") else cfb_top, "side": ftex},
                    },
                )
            emit_bs(bpath, bs_simple(mref))
            emit_item(bpath, mref)

        # --- 5. Create (36 blocks; 100% clean-room seat & sail textures -> 54 PNGs) ---
        seat_top_tex = emit_img(f"cr_create_seat_top_{c}", make_create_seat_top(rgb, ca._hash_bytes(f"df:seat_top:{c}")))
        seat_side_tex = emit_img(f"cr_create_seat_side_{c}", make_create_seat_side(rgb, ca._hash_bytes(f"df:seat_side:{c}")))
        sail_tex = emit_img(f"cr_create_sail_{c}", make_create_sail(rgb, ca._hash_bytes(f"df:sail:{c}")))

        seat_path = f"create_{c}_seat"
        seat_m = emit_mb(
            seat_path,
            {
                "textures": {"top": seat_top_tex, "side": seat_side_tex, "particle": seat_top_tex},
                "elements": [
                    {
                        "from": [0, 0, 0],
                        "to": [16, 8, 16],
                        "faces": {
                            "down": {"texture": "#side", "cullface": "down"},
                            "up": {"texture": "#top"},
                            "north": {"texture": "#side"},
                            "south": {"texture": "#side"},
                            "west": {"texture": "#side"},
                            "east": {"texture": "#side"},
                        },
                    }
                ],
            },
        )
        emit_bs(seat_path, bs_simple(seat_m))
        emit_item(seat_path, seat_m)

        sail_path = f"create_{c}_sail"
        sail_m = emit_mb(
            sail_path,
            {"parent": "minecraft:block/cube_all", "textures": {"all": sail_tex}},
        )
        emit_bs(sail_path, bs_simple(sail_m))
        emit_item(sail_path, sail_m)

        # --- 6. ElevatorID (18 blocks; 100% clean-room elevator pad -> 18 PNGs) ---
        elev_tex = emit_img(f"cr_elevator_{c}", make_elevator(rgb, ca._hash_bytes(f"df:elevator:{c}")))
        elev_path = f"elevatorid_{c}_elevator"
        elev_m = emit_mb(elev_path, {"parent": "minecraft:block/cube_all", "textures": {"all": elev_tex}})
        emit_bs(elev_path, bs_simple(elev_m))
        emit_item(elev_path, elev_m)

        # --- 7. Handcrafted (18 blocks + 18 items; 18 block PNGs + 18 item PNGs) ---
        cush_tex = emit_img(f"cr_hc_cushion_{c}", make_hc_cushion(rgb, ca._hash_bytes(f"df:cushion:{c}")))
        cush_path = f"handcrafted_{c}_cushion"
        cush_m = emit_mb(
            cush_path,
            {
                "textures": {"all": cush_tex, "particle": cush_tex},
                "elements": [
                    {
                        "from": [1, 0, 1],
                        "to": [15, 5, 15],
                        "faces": {
                            "down": {"texture": "#all", "cullface": "down"},
                            "up": {"texture": "#all"},
                            "north": {"texture": "#all"},
                            "south": {"texture": "#all"},
                            "west": {"texture": "#all"},
                            "east": {"texture": "#all"},
                        },
                    }
                ],
            },
        )
        emit_bs(cush_path, bs_simple(cush_m))
        emit_item(cush_path, cush_m)

        sheet_path = f"handcrafted_{c}_sheet"
        sheet_tex = emit_item_img(sheet_path, make_hc_sheet_item(rgb))
        sheet_im = emit_mi(sheet_path, {"parent": "minecraft:item/generated", "textures": {"layer0": sheet_tex}})
        emit_item(sheet_path, sheet_im, is_standalone_item=True)

        # --- 8. Luminax (216 blocks; 36 PNGs) ---
        for bright, prefix in ((True, f"luminax_{c}"), (False, f"luminax_dim_{c}")):
            tex = emit_tex(f"cr_lum_{'b' if bright else 'd'}_{c}", make_luminax(rgb, bright))
            t_all = {"all": tex}
            t_bst = {"bottom": tex, "top": tex, "side": tex}
            t_wall = {"wall": tex}
            t_tex = {"texture": tex}

            b_m = emit_mb(f"{prefix}_luminax_block", {"parent": "minecraft:block/cube_all", "textures": t_all})
            emit_bs(f"{prefix}_luminax_block", bs_simple(b_m))
            emit_item(f"{prefix}_luminax_block", b_m)

            st_s = emit_mb(f"{prefix}_luminax_stairs", {"parent": "minecraft:block/stairs", "textures": t_bst})
            st_i = emit_mb(f"{prefix}_luminax_stairs_inner", {"parent": "minecraft:block/inner_stairs", "textures": t_bst})
            st_o = emit_mb(f"{prefix}_luminax_stairs_outer", {"parent": "minecraft:block/outer_stairs", "textures": t_bst})
            emit_bs(f"{prefix}_luminax_stairs", bs_stairs(st_s, st_i, st_o))
            emit_item(f"{prefix}_luminax_stairs", st_s)

            sl_b = emit_mb(f"{prefix}_luminax_slab", {"parent": "minecraft:block/slab", "textures": t_bst})
            sl_t = emit_mb(f"{prefix}_luminax_slab_top", {"parent": "minecraft:block/slab_top", "textures": t_bst})
            emit_bs(f"{prefix}_luminax_slab", bs_slab(sl_b, sl_t, b_m))
            emit_item(f"{prefix}_luminax_slab", sl_b)

            w_p = emit_mb(f"{prefix}_luminax_wall_post", {"parent": "minecraft:block/template_wall_post", "textures": t_wall})
            w_s = emit_mb(f"{prefix}_luminax_wall_side", {"parent": "minecraft:block/template_wall_side", "textures": t_wall})
            w_st = emit_mb(f"{prefix}_luminax_wall_side_tall", {"parent": "minecraft:block/template_wall_side_tall", "textures": t_wall})
            w_inv = emit_mb(f"{prefix}_luminax_wall_inventory", {"parent": "minecraft:block/wall_inventory", "textures": t_wall})
            emit_bs(f"{prefix}_luminax_wall", bs_wall(w_p, w_s, w_st))
            emit_item(f"{prefix}_luminax_wall", w_inv)

            pp_u = emit_mb(f"{prefix}_luminax_pressure_plate", {"parent": "minecraft:block/pressure_plate_up", "textures": t_tex})
            pp_d = emit_mb(f"{prefix}_luminax_pressure_plate_down", {"parent": "minecraft:block/pressure_plate_down", "textures": t_tex})
            emit_bs(f"{prefix}_luminax_pressure_plate", bs_pressure_plate(pp_u, pp_d))
            emit_item(f"{prefix}_luminax_pressure_plate", pp_u)

            bt_u = emit_mb(f"{prefix}_luminax_button", {"parent": "minecraft:block/button", "textures": t_tex})
            bt_p = emit_mb(f"{prefix}_luminax_button_pressed", {"parent": "minecraft:block/button_pressed", "textures": t_tex})
            bt_inv = emit_mb(f"{prefix}_luminax_button_inventory", {"parent": "minecraft:block/button_inventory", "textures": t_tex})
            emit_bs(f"{prefix}_luminax_button", bs_button(bt_u, bt_p))
            emit_item(f"{prefix}_luminax_button", bt_inv)

        # --- 9. Productive Bees (18 blocks; template=bone_block needs axis=x/y/z -> 18 PNGs) ---
        pb_tex = emit_img(f"cr_pb_petrified_honey_{c}", make_petrified_honey(rgb, ca._hash_bytes(f"df:pb_honey:{c}")))
        pb_path = f"productivebees_{c}_petrified_honey"
        pb_m = emit_mb(pb_path, {"parent": "minecraft:block/cube_all", "textures": {"all": pb_tex}})
        emit_bs(pb_path, bs_axis(pb_m))
        emit_item(pb_path, pb_m)

        # --- 10. Productive Metalworks (108 blocks; 108 PNGs) ---
        for v in PMW_VARIANTS:
            tex = emit_tex(f"cr_pmw_{v}_{c}", make_pmw_texture(rgb, v))
            bpath = f"productivemetalworks_{c}_{v}"
            mref = emit_mb(bpath, {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            emit_bs(bpath, bs_simple(mref))
            emit_item(bpath, mref)

        # --- 11. Regions Unexplored (54 blocks; shared painted planks texture -> 18 PNGs) ---
        ru_tex = emit_img(
            f"cr_ru_planks_{c}",
            ca.make_texture("dyenamicsandfriends", f"{c}_painted_planks", is_block=True, category="planks", color=rgb),
        )
        ru_bst = {"bottom": ru_tex, "top": ru_tex, "side": ru_tex}
        pl_path = f"regions_unexplored_{c}_painted_planks"
        pl_m = emit_mb(pl_path, {"parent": "minecraft:block/cube_all", "textures": {"all": ru_tex}})
        emit_bs(pl_path, bs_simple(pl_m))
        emit_item(pl_path, pl_m)

        st_path = f"regions_unexplored_{c}_painted_stairs"
        ru_st_s = emit_mb(st_path, {"parent": "minecraft:block/stairs", "textures": ru_bst})
        ru_st_i = emit_mb(f"{st_path}_inner", {"parent": "minecraft:block/inner_stairs", "textures": ru_bst})
        ru_st_o = emit_mb(f"{st_path}_outer", {"parent": "minecraft:block/outer_stairs", "textures": ru_bst})
        emit_bs(st_path, bs_stairs(ru_st_s, ru_st_i, ru_st_o))
        emit_item(st_path, ru_st_s)

        sl_path = f"regions_unexplored_{c}_painted_slab"
        ru_sl_b = emit_mb(sl_path, {"parent": "minecraft:block/slab", "textures": ru_bst})
        ru_sl_t = emit_mb(f"{sl_path}_top", {"parent": "minecraft:block/slab_top", "textures": ru_bst})
        emit_bs(sl_path, bs_slab(ru_sl_b, ru_sl_t, pl_m))
        emit_item(sl_path, ru_sl_b)

    # Complete clean-room lang/en_us.json (936 blocks + 18 standalone items + tab title).
    cc.write_json(df_root / "lang" / "en_us.json", lang)

    return {
        "block_pngs": tex_count,
        "item_pngs": item_tex_count,
        "blockstates": bs_count,
        "models": model_count,
        "items": item_def_count,
        "lang_keys": len(lang),
    }


def main() -> None:
    data_counts = generate_clean_room_data()
    asset_counts = generate_clean_room_assets()
    print(f"[CLEAN_ROOM_ORIGINAL] data:   {data_counts}")
    print(f"[CLEAN_ROOM_ORIGINAL] assets: {asset_counts}")
    print("[CLEAN_ROOM_ORIGINAL] Zero [[jar]] deps; zero upstream jar reads or copies.")


if __name__ == "__main__":
    main()
