#!/usr/bin/env python3
"""Generate clean-room data & asset overrides for Dyenamics and Friends.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- NEVER emits files under foreign compat namespaces (botanypots, luminax, etc.).
- Top-level jar assets (elevatorid, productivebees, regions_unexplored, lang/en_us.json,
  comforts/handcrafted item icons, create/handcrafted block textures) are layered via
  [[jar]] in horizon-mod.toml with exact SHA-512.
- Clean-room blockstates, models, MC 26.4.1 items/*.json, and deterministic procedural
  16x16 RGBA PNGs cover:
  1. All 4 compat_packs-only modules (botanypots, connectedglass, cookingforblockheads,
     luminax) plus productivemetalworks (foundry_capacitor & textures in compat_packs/,
     blockstate properties mismatching vanilla templates).
  2. Top-level modules whose jar models inherit missing foreign parents/textures or
     whose jar blockstate properties mismatch Horizon templates (comforts, create,
     handcrafted).
- Clean-room data/ emits:
  - 451 active MC 26.4.1 self-contained recipes (green_dye + 450 compat_packs recipes
    with zero foreign items, zero foreign outputs, zero #c: tags).
  - 936 MC 26.4.1 block loot tables (pool-level singular survives_explosion condition).
  - 17 minecraft block/item tags (all required: false).
"""
from __future__ import annotations

import json
import shutil
import struct
import sys
import zipfile
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/dyenamicsandfriends-1.21.1-2.2.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# Exact RGB values matching mod/src/rules.rs (DyenamicColor::color_rgb)
COLOR_RGB: dict[str, int] = {
    "peach": 0xBF9873,
    "aquamarine": 0x2C7D7F,
    "fluorescent": 0xEEE9B6,
    "mint": 0x89E8B8,
    "maroon": 0x910000,
    "bubblegum": 0xF771C6,
    "lavender": 0xDD99FF,
    "persimmon": 0xD24119,
    "cherenkov": 0x0198CF,
    "amber": 0xD37319,
    "honey": 0xFFB446,
    "ultramarine": 0x5649FF,
    "spring_green": 0xC3FF99,
    "rose": 0xFF2865,
    "navy": 0x1C2871,
    "icy_blue": 0x9EEAFF,
    "wine": 0x721E5B,
    "conifer": 0xBADA55,
}
COLORS = list(COLOR_RGB.keys())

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
# Pure-Python deterministic RGBA PNG writer (clean-room procedural textures)
# ---------------------------------------------------------------------------

def _png_chunk(ctype: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(ctype + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", crc)


def write_rgba_png(path: Path, pixels: list[list[tuple[int, int, int, int]]]) -> None:
    h = len(pixels)
    w = len(pixels[0])
    raw = bytearray()
    for row in pixels:
        raw.append(0)  # filter type 0 (None)
        for r, g, b, a in row:
            raw.extend((max(0, min(255, r)), max(0, min(255, g)), max(0, min(255, b)), max(0, min(255, a))))
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    data = b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + _png_chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def rgb_tuple(hex_rgb: int) -> tuple[int, int, int]:
    return ((hex_rgb >> 16) & 0xFF, (hex_rgb >> 8) & 0xFF, hex_rgb & 0xFF)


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
    if data_dir.exists():
        shutil.rmtree(data_dir)

    # 1. Clean-room blue + yellow -> 2x green dye shapeless recipe (26.4.1 format)
    cc.write_json(
        data_dir / "dyenamicsandfriends" / "recipe" / "green_dye.json",
        {
            "type": "minecraft:crafting_shapeless",
            "group": "green_dye",
            "ingredients": ["minecraft:blue_dye", "minecraft:yellow_dye"],
            "result": {"id": "minecraft:green_dye", "count": 2},
        },
    )

    # 2. Clean-room self-contained recipes from compat_packs (zero foreign deps / #c: tags)
    recipe_count = 1
    with zipfile.ZipFile(JAR_PATH, "r") as zf:
        for mod in ("botanypots", "connectedglass", "luminax", "regions_unexplored"):
            prefix = f"compat_packs/{mod}/data/dyenamicsandfriends/recipe/"
            for name in sorted(zf.namelist()):
                if not name.startswith(prefix) or not name.endswith(".json"):
                    continue
                raw = json.loads(zf.read(name).decode("utf-8"))
                conv = convert_self_only_recipe(raw)
                if conv is None:
                    continue
                stem = Path(name).stem
                cc.write_json(
                    data_dir / "dyenamicsandfriends" / "recipe" / f"{mod}_{stem}.json",
                    conv,
                )
                recipe_count += 1

    # 3. Clean-room MC 26.4.1 self-drop loot tables for all 936 blocks
    all_ids = build_all_block_ids()
    for full_id in all_ids:
        _, path = full_id.split(":", 1)
        cc.write_json(
            data_dir / "dyenamicsandfriends" / "loot_table" / "blocks" / f"{path}.json",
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

    tex_count = 0
    bs_count = 0
    model_count = 0
    item_def_count = 0

    def emit_tex(name: str, pixels: list[list[tuple[int, int, int, int]]]) -> str:
        nonlocal tex_count
        write_rgba_png(tx_dir / f"{name}.png", pixels)
        tex_count += 1
        return f"dyenamicsandfriends:block/{name}"

    def emit_bs(block_path: str, payload: dict) -> None:
        nonlocal bs_count
        cc.write_json(bs_dir / f"{block_path}.json", payload)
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

    def emit_item(item_path: str, model_ref: str) -> None:
        nonlocal item_def_count
        cc.write_json(it_dir / f"{item_path}.json", item_def(model_ref))
        item_def_count += 1

    for c in COLORS:
        rgb = rgb_tuple(COLOR_RGB[c])

        # --- 1. Botany Pots (162 blocks; compat_packs-only) ---
        pot_top_norm = emit_tex(f"cr_bp_top_{c}", make_pot_top(rgb, False))
        pot_top_hop = emit_tex(f"cr_bp_top_hopper_{c}", make_pot_top(rgb, True))
        side_cache = {
            ("terracotta", False): emit_tex(f"cr_bp_tc_{c}", make_pot_side(rgb, "terracotta", False)),
            ("terracotta", True): emit_tex(f"cr_bp_tcw_{c}", make_pot_side(rgb, "terracotta", True)),
            ("concrete", False): emit_tex(f"cr_bp_cc_{c}", make_pot_side(rgb, "concrete", False)),
            ("concrete", True): emit_tex(f"cr_bp_ccw_{c}", make_pot_side(rgb, "concrete", True)),
            ("glazed_terracotta", False): emit_tex(f"cr_bp_gt_{c}", make_pot_side(rgb, "glazed", False)),
            ("glazed_terracotta", True): emit_tex(f"cr_bp_gtw_{c}", make_pot_side(rgb, "glazed", True)),
        }
        for v in BOTANY_VARIANTS:
            base = "glazed_terracotta" if v.startswith("glazed_terracotta") else ("concrete" if v.startswith("concrete") else "terracotta")
            waxed = "_waxed_" in v
            hopper = "_hopper_" in v
            stex = side_cache[(base, waxed)]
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

        # --- 2. Comforts (36 blocks; clean-room pad block model + [[jar]] item icons) ---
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
            # Item icon exists in top-level [[jar]] assets/dyenamicsandfriends/models/item/
            emit_item(bpath, f"dyenamicsandfriends:item/{bpath}")

        # --- 3. Connected Glass (126 blocks; compat_packs-only, exact upstream IDs) ---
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

        # --- 4. Cooking for Blockheads (144 blocks; compat_packs-only) ---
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

        # --- 5. Create (36 blocks; clean-room models using top-level [[jar]] textures) ---
        seat_path = f"create_{c}_seat"
        seat_m = emit_mb(
            seat_path,
            {
                "textures": {
                    "top": f"dyenamicsandfriends:block/create/seat/top_{c}",
                    "side": f"dyenamicsandfriends:block/create/seat/side_{c}",
                    "particle": f"dyenamicsandfriends:block/create/seat/top_{c}",
                },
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
            {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"dyenamicsandfriends:block/create/sail/canvas_{c}"},
            },
        )
        emit_bs(sail_path, bs_simple(sail_m))
        emit_item(sail_path, sail_m)

        # --- 6. ElevatorID (18 blocks; fully self-contained in top-level [[jar]]) ---
        emit_item(f"elevatorid_{c}_elevator", f"dyenamicsandfriends:item/elevatorid_{c}_elevator")

        # --- 7. Handcrafted (18 blocks + 18 items; clean-room cushion model using [[jar]] texture) ---
        cush_path = f"handcrafted_{c}_cushion"
        cush_m = emit_mb(
            cush_path,
            {
                "textures": {
                    "all": f"dyenamicsandfriends:block/handcrafted/cushion/{c}_cushion",
                    "particle": f"dyenamicsandfriends:block/handcrafted/cushion/{c}_cushion",
                },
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
        emit_item(cush_path, f"dyenamicsandfriends:item/{cush_path}")
        emit_item(f"handcrafted_{c}_sheet", f"dyenamicsandfriends:item/handcrafted_{c}_sheet")

        # --- 8. Luminax (216 blocks; compat_packs-only, exact template-matching blockstates) ---
        for bright, prefix in ((True, f"luminax_{c}"), (False, f"luminax_dim_{c}")):
            tex = emit_tex(f"cr_lum_{'b' if bright else 'd'}_{c}", make_luminax(rgb, bright))
            t_all = {"all": tex}
            t_bst = {"bottom": tex, "top": tex, "side": tex}
            t_wall = {"wall": tex}
            t_tex = {"texture": tex}

            # block
            b_m = emit_mb(f"{prefix}_luminax_block", {"parent": "minecraft:block/cube_all", "textures": t_all})
            emit_bs(f"{prefix}_luminax_block", bs_simple(b_m))
            emit_item(f"{prefix}_luminax_block", b_m)

            # stairs
            st_s = emit_mb(f"{prefix}_luminax_stairs", {"parent": "minecraft:block/stairs", "textures": t_bst})
            st_i = emit_mb(f"{prefix}_luminax_stairs_inner", {"parent": "minecraft:block/inner_stairs", "textures": t_bst})
            st_o = emit_mb(f"{prefix}_luminax_stairs_outer", {"parent": "minecraft:block/outer_stairs", "textures": t_bst})
            emit_bs(f"{prefix}_luminax_stairs", bs_stairs(st_s, st_i, st_o))
            emit_item(f"{prefix}_luminax_stairs", st_s)

            # slab
            sl_b = emit_mb(f"{prefix}_luminax_slab", {"parent": "minecraft:block/slab", "textures": t_bst})
            sl_t = emit_mb(f"{prefix}_luminax_slab_top", {"parent": "minecraft:block/slab_top", "textures": t_bst})
            emit_bs(f"{prefix}_luminax_slab", bs_slab(sl_b, sl_t, b_m))
            emit_item(f"{prefix}_luminax_slab", sl_b)

            # wall
            w_p = emit_mb(f"{prefix}_luminax_wall_post", {"parent": "minecraft:block/template_wall_post", "textures": t_wall})
            w_s = emit_mb(f"{prefix}_luminax_wall_side", {"parent": "minecraft:block/template_wall_side", "textures": t_wall})
            w_st = emit_mb(f"{prefix}_luminax_wall_side_tall", {"parent": "minecraft:block/template_wall_side_tall", "textures": t_wall})
            w_inv = emit_mb(f"{prefix}_luminax_wall_inventory", {"parent": "minecraft:block/wall_inventory", "textures": t_wall})
            emit_bs(f"{prefix}_luminax_wall", bs_wall(w_p, w_s, w_st))
            emit_item(f"{prefix}_luminax_wall", w_inv)

            # pressure_plate
            pp_u = emit_mb(f"{prefix}_luminax_pressure_plate", {"parent": "minecraft:block/pressure_plate_up", "textures": t_tex})
            pp_d = emit_mb(f"{prefix}_luminax_pressure_plate_down", {"parent": "minecraft:block/pressure_plate_down", "textures": t_tex})
            emit_bs(f"{prefix}_luminax_pressure_plate", bs_pressure_plate(pp_u, pp_d))
            emit_item(f"{prefix}_luminax_pressure_plate", pp_u)

            # button
            bt_u = emit_mb(f"{prefix}_luminax_button", {"parent": "minecraft:block/button", "textures": t_tex})
            bt_p = emit_mb(f"{prefix}_luminax_button_pressed", {"parent": "minecraft:block/button_pressed", "textures": t_tex})
            bt_inv = emit_mb(f"{prefix}_luminax_button_inventory", {"parent": "minecraft:block/button_inventory", "textures": t_tex})
            emit_bs(f"{prefix}_luminax_button", bs_button(bt_u, bt_p))
            emit_item(f"{prefix}_luminax_button", bt_inv)

        # --- 9. Productive Bees (18 blocks; fully self-contained in top-level [[jar]]) ---
        emit_item(f"productivebees_{c}_petrified_honey", f"dyenamicsandfriends:item/productivebees_{c}_petrified_honey")

        # --- 10. Productive Metalworks (108 blocks; textures in compat_packs/, matching template) ---
        for v in PMW_VARIANTS:
            tex = emit_tex(f"cr_pmw_{v}_{c}", make_pmw_texture(rgb, v))
            bpath = f"productivemetalworks_{c}_{v}"
            mref = emit_mb(bpath, {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            emit_bs(bpath, bs_simple(mref))
            emit_item(bpath, mref)

        # --- 11. Regions Unexplored (54 blocks; fully self-contained in top-level [[jar]]) ---
        for suffix in ("painted_planks", "painted_stairs", "painted_slab"):
            emit_item(
                f"regions_unexplored_{c}_{suffix}",
                f"dyenamicsandfriends:item/regions_unexplored_{c}_{suffix}",
            )

    # Clean-room blocks.json atlas listing comforts entity dirs + top-level nested block subdirs
    cc.write_json(
        assets_dir / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "directory", "source": "entity/comforts/hammock", "prefix": "entity/comforts/hammock/"},
                {"type": "directory", "source": "entity/comforts/sleeping_bag", "prefix": "entity/comforts/sleeping_bag/"},
                {"type": "directory", "source": "block/create", "prefix": "block/create/"},
                {"type": "directory", "source": "block/elevatorid", "prefix": "block/elevatorid/"},
                {"type": "directory", "source": "block/handcrafted", "prefix": "block/handcrafted/"},
                {"type": "directory", "source": "block/productivebees", "prefix": "block/productivebees/"},
                {"type": "directory", "source": "block/regions_unexplored", "prefix": "block/regions_unexplored/"},
            ]
        },
    )

    return {
        "textures": tex_count,
        "blockstates": bs_count,
        "models": model_count,
        "items": item_def_count,
    }


def main() -> None:
    data_counts = generate_clean_room_data()
    asset_counts = generate_clean_room_assets()
    print(f"[ARR clean-room] data:   {data_counts}")
    print(f"[ARR clean-room] assets: {asset_counts}")
    print(
        f"[ARR policy] Zero files extracted byte-identically from {JAR_PATH.name}. "
        "Top-level jar assets (elevatorid, productivebees, regions_unexplored, lang/en_us.json, "
        "comforts/handcrafted icons, create/handcrafted block textures) layer via [[jar]]."
    )


if __name__ == "__main__":
    main()
