#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content & procedural assets for Create Aeronautics.

Asset policy: ARR_USE_JAR
- ZERO files are extracted or copied from upstream `assets/` (All Rights Reserved).
- All textures (16x16 RGBA PNG), blockstates, models, 26.4.1 item definitions,
  and English lang files are generated procedurally from clean-room code.
- Upstream `LICENSE.md` explicitly places all code and non-asset `data/` under MIT;
  we inspect nested jar metadata/data for exact IDs and MIT-licensed vanilla-clean
  recipes, normalize them to Horizon 26.4.1 format, and strip absent external refs.
"""
from __future__ import annotations

import io
import json
import shutil
import struct
import zlib
import zipfile
from pathlib import Path
from typing import Any

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/create-aeronautics-bundled-1.21.1-1.3.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

DYE_COLORS: dict[str, tuple[int, int, int]] = {
    "white": (235, 238, 240),
    "orange": (232, 128, 38),
    "magenta": (196, 78, 184),
    "light_blue": (92, 178, 224),
    "yellow": (238, 206, 56),
    "lime": (118, 202, 48),
    "pink": (236, 146, 176),
    "gray": (84, 92, 98),
    "light_gray": (162, 166, 168),
    "cyan": (42, 148, 158),
    "purple": (132, 62, 178),
    "blue": (56, 86, 186),
    "brown": (122, 78, 48),
    "green": (82, 124, 42),
    "red": (182, 48, 44),
    "black": (36, 38, 44),
}

# Authoritative block & standalone item lists across the three bundled modules.
# Exact IDs match Create Aeronautics 1.3.2 (aeronautics, offroad, simulated).
NON_ITEM_BLOCKS = {
    ("aeronautics", "levitite_blend"),
    ("simulated", "paired_docking_connector"),
}

NO_SELF_DROP_BLOCKS = {
    ("aeronautics", "levitite_blend"),
    ("aeronautics", "levitite"),
    ("aeronautics", "pearlescent_levitite"),
    ("simulated", "paired_docking_connector"),
}

EXTRA_ITEMS: dict[str, list[str]] = {
    "aeronautics": [
        "aviators_goggles",
        "end_stone_powder",
        "levitite_blend_bucket",
        "music_disc_cloud_skipper",
    ],
    "offroad": [
        "small_tire",
        "tire",
        "large_tire",
        "monstrous_tire",
    ],
    "simulated": [
        "contraption_diagram",
        "creative_physics_staff",
        "engine_assembly",
        "gyroscopic_mechanism",
        "honey_glue",
        "incomplete_engine_assembly",
        "incomplete_gyroscopic_mechanism",
        "plunger_launcher",
        "rope_coupling",
    ],
}

# Simple clean-room PNG writer (stdlib only: struct + zlib)
def png_chunk(chunk_type: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(chunk_type + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + chunk_type + data + struct.pack(">I", crc)


def write_png(path: Path, pixels: list[list[tuple[int, int, int, int]]]) -> None:
    h = len(pixels)
    w = len(pixels[0])
    raw = bytearray()
    for row in pixels:
        raw.append(0)  # filter type 0 (None)
        for r, g, b, a in row:
            raw.extend((max(0, min(255, r)), max(0, min(255, g)), max(0, min(255, b)), max(0, min(255, a))))
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    data = b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr) + png_chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + png_chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def shade(rgb: tuple[int, int, int], factor: float, alpha: int = 255) -> tuple[int, int, int, int]:
    return (
        max(0, min(255, int(rgb[0] * factor))),
        max(0, min(255, int(rgb[1] * factor))),
        max(0, min(255, int(rgb[2] * factor))),
        alpha,
    )


def find_dye(name: str) -> tuple[str, tuple[int, int, int]] | None:
    for dye in sorted(DYE_COLORS.keys(), key=len, reverse=True):
        if name.startswith(dye + "_"):
            return dye, DYE_COLORS[dye]
    return None


def make_texture(name: str, is_item: bool) -> list[list[tuple[int, int, int, int]]]:
    """Generate a crisp 16x16 clean-room procedural texture keyed by id."""
    img = [[(0, 0, 0, 0) for _ in range(16)] for _ in range(16)]
    dye_info = find_dye(name)

    def fill(rgb: tuple[int, int, int], border_f: float = 0.72, rivet: bool = False) -> None:
        for y in range(16):
            for x in range(16):
                edge = x in (0, 15) or y in (0, 15)
                grain = 1.0 + (((x * 7 + y * 13) % 5) - 2) * 0.025
                f = border_f if edge else grain
                if rivet and (x in (2, 13) and y in (2, 13)):
                    f = 1.28
                img[y][x] = shade(rgb, f)

    if "envelope_encased_shaft" in name:
        c = dye_info[1] if dye_info else (220, 220, 220)
        fill(c, border_f=0.70, rivet=False)
        for y in range(4, 12):
            for x in range(4, 12):
                edge = x in (4, 11) or y in (4, 11)
                img[y][x] = shade((108, 114, 122), 0.72 if edge else 1.05)
        for i in range(6, 10):
            img[i][i] = shade((195, 200, 206), 1.0)
    elif "envelope" in name:
        c = dye_info[1] if dye_info else (220, 220, 220)
        for y in range(16):
            for x in range(16):
                weave = 0.94 if ((x + y) % 2 == 0) else 1.04
                seam = (x in (0, 15) or y in (0, 15) or x == 8 or y == 8)
                f = 0.72 if (x in (0, 15) or y in (0, 15)) else (0.84 if seam else weave)
                img[y][x] = shade(c, f)
    elif "symmetric_sail" in name:
        c = dye_info[1] if dye_info else (238, 232, 212)
        for y in range(16):
            for x in range(16):
                frame = x in (0, 1, 14, 15) or y in (0, 1, 14, 15) or x in (7, 8) or y in (7, 8)
                if frame:
                    img[y][x] = shade((154, 112, 66), 0.85 if (x in (0, 15) or y in (0, 15)) else 1.05)
                else:
                    img[y][x] = shade(c, 0.96 if (x + y) % 3 == 0 else 1.02)
    elif "portable_engine" in name:
        c = dye_info[1] if dye_info else (182, 48, 44)
        fill(c, border_f=0.68, rivet=True)
        for y in range(5, 11):
            for x in range(3, 13):
                img[y][x] = shade((198, 156, 72), 0.82 if y in (5, 10) else 1.08)
        for x in range(5, 11):
            img[7][x] = shade((255, 142, 48), 1.0)
            img[8][x] = shade((255, 206, 86), 1.0)
    elif "nameplate" in name:
        c = dye_info[1] if dye_info else (230, 230, 230)
        fill(c, border_f=0.65, rivet=True)
        for x in range(4, 12):
            img[6][x] = shade((44, 42, 46), 1.0)
            img[9][x] = shade((44, 42, 46), 1.0)
    elif "handle" in name:
        c = dye_info[1] if dye_info else ((184, 106, 68) if "copper" in name else (178, 184, 190))
        fill((72, 76, 84), border_f=0.68, rivet=True)
        for x in range(3, 13):
            img[3][x] = shade(c, 1.1)
            img[4][x] = shade(c, 0.9)
        for y in range(4, 12):
            img[y][3] = shade(c, 0.95)
            img[y][12] = shade(c, 0.95)
    elif "levitite" in name:
        base = (212, 138, 242) if "pearlescent" in name else ((104, 214, 238) if "blend" in name else (128, 224, 206))
        for y in range(16):
            for x in range(16):
                diag = (x + y * 2) % 7
                f = 1.25 if diag == 0 else (0.78 if diag == 4 else 0.98)
                if x in (0, 15) or y in (0, 15):
                    f *= 0.8
                img[y][x] = shade(base, f, 210 if name == "levitite_blend" else 255)
        if is_item and "bucket" in name:
            for y in range(16):
                for x in range(16):
                    img[y][x] = (0, 0, 0, 0)
            for y in range(5, 14):
                for x in range(4, 12):
                    img[y][x] = shade((152, 158, 166), 0.78 if x in (4, 11) or y == 13 else 1.05)
            for y in range(4, 7):
                for x in range(5, 11):
                    img[y][x] = shade(base, 1.1)
    elif "propeller" in name:
        base = (196, 152, 72) if "smart" in name else ((132, 138, 142) if "andesite" in name else ((154, 114, 72) if "wooden" in name else (178, 142, 82)))
        fill((118, 92, 62), border_f=0.68, rivet=True)
        for i in range(2, 14):
            img[i][7] = shade(base, 1.15)
            img[i][8] = shade(base, 0.95)
            img[7][i] = shade(base, 1.15)
            img[8][i] = shade(base, 0.95)
        for y in range(6, 10):
            for x in range(6, 10):
                img[y][x] = shade((218, 178, 86), 1.05)
    elif "burner" in name or "steam_vent" in name:
        base = (182, 108, 66) if "burner" in name else (154, 162, 170)
        fill(base, border_f=0.68, rivet=True)
        accent = (255, 146, 46) if "burner" in name else (220, 236, 248)
        for y in range(4, 12):
            for x in range(4, 12):
                img[y][x] = shade(accent, 1.1 if (x + y) % 2 == 0 else 0.85)
    elif "tire" in name:
        r = 4 if "small" in name else (5 if name == "tire" else (6 if "large" in name else 7))
        for y in range(16):
            for x in range(16):
                d = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5
                if abs(d - r * 0.82) <= 1.8:
                    tread = 0.82 if (x + y) % 2 == 0 else 1.08
                    img[y][x] = shade((44, 46, 52), tread)
                elif d <= r * 0.48:
                    img[y][x] = shade((168, 172, 178), 1.05 if d > 1.2 else 0.7)
    elif "sensor" in name or "laser" in name or "receiver" in name:
        fill((188, 148, 72), border_f=0.68, rivet=True)
        eye = (232, 62, 58) if ("laser" in name or "optical" in name) else ((68, 198, 232) if "altitude" in name else ((96, 224, 128) if "velocity" in name else (238, 206, 72)))
        for y in range(5, 11):
            for x in range(5, 11):
                img[y][x] = shade(eye, 1.15 if (x in (6, 7) and y in (6, 7)) else 0.88)
    elif "magnet" in name:
        fill((112, 118, 128), border_f=0.68, rivet=True)
        for y in range(3, 13):
            img[y][4] = shade((212, 56, 56), 1.0)
            img[y][5] = shade((212, 56, 56), 0.9)
            img[y][10] = shade((56, 116, 212), 1.0)
            img[y][11] = shade((56, 116, 212), 0.9)
        for x in range(4, 12):
            img[11][x] = shade((184, 188, 194), 1.0)
            img[12][x] = shade((184, 188, 194), 0.85)
    elif "accumulator" in name or "inductor" in name:
        fill((164, 122, 68), border_f=0.68, rivet=True)
        glow = (236, 68, 48) if "accumulator" in name else (88, 198, 238)
        for y in range(4, 12):
            for x in range(6, 10):
                img[y][x] = shade(glow, 1.0 + (y % 2) * 0.12)
    elif "rope" in name or "tether" in name:
        if is_item:
            for y in range(3, 13):
                for x in range(3, 13):
                    d = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5
                    if 2.0 <= d <= 5.2:
                        img[y][x] = shade((186, 154, 98), 0.85 if (x + y) % 2 == 0 else 1.08)
        else:
            fill((142, 108, 68), border_f=0.68, rivet=True)
            for y in range(5, 11):
                for x in range(4, 12):
                    img[y][x] = shade((198, 168, 108), 0.88 if y % 2 == 0 else 1.06)
    elif "steering_wheel" in name:
        fill((118, 90, 56), border_f=0.68, rivet=True)
        for y in range(16):
            for x in range(16):
                d = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5
                if 4.0 <= d <= 5.6 or (abs(x - 7.5) < 1.0 and 2 <= y <= 13) or (abs(y - 7.5) < 1.0 and 2 <= x <= 13):
                    img[y][x] = shade((212, 174, 86), 1.05)
    elif "throttle" in name:
        fill((108, 112, 118), border_f=0.68, rivet=True)
        for y in range(3, 13):
            img[y][7] = shade((46, 48, 52), 1.0)
            img[y][8] = shade((46, 48, 52), 1.0)
        for x in range(4, 12):
            img[5][x] = shade((212, 62, 54), 1.08)
            img[6][x] = shade((212, 62, 54), 0.9)
    elif "physics_assembler" in name or "docking" in name or "navigation_table" in name:
        base = (82, 134, 168) if "assembler" in name else ((136, 146, 158) if "docking" in name else (112, 154, 126))
        fill(base, border_f=0.68, rivet=True)
        for y in range(4, 12):
            for x in range(4, 12):
                if x in (4, 11) or y in (4, 11) or x == y:
                    img[y][x] = shade((234, 212, 126), 1.05)
    elif "aviators_goggles" in name:
        for y in range(5, 11):
            for x in range(1, 15):
                if x in (1, 14) and y in (6, 7, 8):
                    img[y][x] = shade((112, 74, 42), 1.0)
                elif 2 <= x <= 6 or 9 <= x <= 13:
                    rim = y in (5, 10) or x in (2, 6, 9, 13)
                    img[y][x] = shade((204, 162, 74) if rim else (116, 206, 238), 1.0)
                elif y in (6, 7):
                    img[y][x] = shade((184, 142, 62), 1.0)
    elif "music_disc" in name:
        for y in range(16):
            for x in range(16):
                d = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5
                if d <= 6.2:
                    if d <= 2.1:
                        img[y][x] = shade((124, 212, 238), 1.1)
                    else:
                        img[y][x] = shade((38, 42, 52), 0.9 if int(d * 2) % 2 == 0 else 1.25)
    elif "creative_physics_staff" in name:
        for i in range(2, 14):
            img[15 - i][i] = shade((208, 168, 78), 1.05)
            if i < 13:
                img[14 - i][i] = shade((154, 118, 52), 0.9)
        for y in range(1, 5):
            for x in range(11, 15):
                img[y][x] = shade((92, 232, 248), 1.15 if (x + y) % 2 == 0 else 0.9)
    elif "contraption_diagram" in name:
        for y in range(2, 14):
            for x in range(2, 14):
                edge = x in (2, 13) or y in (2, 13)
                img[y][x] = shade((62, 112, 184) if not edge else (218, 224, 234), 1.0 if (x % 3 == 0 or y % 3 == 0) else 0.9)
    elif is_item:
        # Clean generic gadget / component silhouette
        palette = {
            "end_stone_powder": (224, 222, 168),
            "engine_assembly": (188, 146, 68),
            "incomplete_engine_assembly": (148, 120, 72),
            "gyroscopic_mechanism": (196, 168, 78),
            "incomplete_gyroscopic_mechanism": (146, 126, 76),
            "honey_glue": (232, 178, 54),
            "plunger_launcher": (182, 72, 62),
        }
        base = palette.get(name, (156, 166, 178))
        for y in range(3, 13):
            for x in range(3, 13):
                d = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5
                if d <= 5.0:
                    img[y][x] = shade(base, 0.78 if d > 4.0 else (1.12 if x < 7 and y < 7 else 0.98))
    else:
        # Mechanical block fallback keyed by hash
        h = sum((i + 1) * ord(ch) for i, ch in enumerate(name))
        palette = [(134, 140, 146), (178, 142, 78), (154, 112, 72), (108, 126, 142), (146, 114, 92)]
        fill(palette[h % len(palette)], border_f=0.68, rivet=True)
        for i in range(4, 12):
            img[i][i] = shade((218, 194, 118), 1.0)
            img[i][15 - i] = shade((218, 194, 118), 0.95)
    return img


def human_name(ident: str) -> str:
    return " ".join(w.capitalize() for w in ident.split("_"))


NON_FULL_CUBE_BLOCKS = {
    ("aeronautics", "propeller_bearing"),
    ("aeronautics", "gyroscopic_propeller_bearing"),
    ("aeronautics", "wooden_propeller"),
    ("aeronautics", "andesite_propeller"),
    ("aeronautics", "smart_propeller"),
    ("aeronautics", "mounted_potato_cannon"),
    ("offroad", "wheel_mount"),
    ("offroad", "borehead_bearing"),
    ("offroad", "rockcutting_wheel"),
    ("simulated", "swivel_bearing"),
    ("simulated", "swivel_bearing_link_block"),
    ("simulated", "spring"),
    ("simulated", "auger_shaft"),
    ("simulated", "auger_cog"),
    ("simulated", "steering_wheel"),
    ("simulated", "throttle_lever"),
    ("simulated", "docking_connector"),
    ("simulated", "paired_docking_connector"),
    ("simulated", "rope_connector"),
    ("simulated", "laser_pointer"),
    ("simulated", "laser_sensor"),
    ("simulated", "directional_linked_receiver"),
    ("simulated", "modulating_linked_receiver"),
}

# Standard common tags verified to exist in Horizon 26.4.1 vanilla items/blocks.
COMMON_TAG_INLINE: dict[str, str] = {
    "c:dusts/redstone": "minecraft:redstone",
    "c:gems/amethyst": "minecraft:amethyst_shard",
    "c:leathers": "minecraft:leather",
    "c:nuggets/copper": "minecraft:copper_nugget",
    "c:nuggets/iron": "minecraft:iron_nugget",
    "c:slime_balls": "minecraft:slime_ball",
    "c:stones": "minecraft:stone",
    "c:storage_blocks/coal": "minecraft:coal_block",
    "c:strings": "minecraft:string",
}

def block_props(ns: str, name: str) -> dict[str, Any]:
    """Return Horizon 26.4.1 block definition with valid vanilla block sound IDs."""
    has_item = (ns, name) not in NON_ITEM_BLOCKS
    template = "minecraft:iron_block"
    hardness = 2.0
    resistance = 6.0
    sounds = "minecraft:iron_block"
    requires_tool = True
    occludes = (ns, name) not in NON_FULL_CUBE_BLOCKS
    light = 0

    if "envelope_encased_shaft" in name:
        template = "minecraft:white_wool"
        hardness = 0.8
        resistance = 0.8
        sounds = "minecraft:white_wool"
        requires_tool = False
    elif "envelope" in name:
        template = "minecraft:white_wool"
        hardness = 0.4
        resistance = 0.5
        sounds = "minecraft:white_wool"
        requires_tool = False
    elif "symmetric_sail" in name:
        template = "minecraft:white_wool"
        hardness = 0.4
        resistance = 0.5
        sounds = "minecraft:white_wool"
        requires_tool = False
        occludes = False
    elif "levitite_blend" in name:
        template = "minecraft:glass"
        hardness = 0.2
        resistance = 0.2
        sounds = "minecraft:amethyst_block"
        requires_tool = False
        occludes = False
        light = 8
    elif "levitite" in name:
        template = "minecraft:amethyst_block"
        hardness = 1.8
        resistance = 6.0
        sounds = "minecraft:amethyst_block"
        light = 10 if "pearlescent" in name else 6
    elif "wooden_propeller" in name or "steering_wheel" in name or "navigation_table" in name:
        template = "minecraft:oak_planks"
        hardness = 1.5
        resistance = 3.0
        sounds = "minecraft:oak_planks"
        requires_tool = False
    elif "merging_glue" in name:
        template = "minecraft:honey_block"
        hardness = 0.3
        resistance = 0.3
        sounds = "minecraft:honey_block"
        requires_tool = False
        occludes = False
    elif "burner" in name:
        light = 12
        sounds = "minecraft:copper_block"
    elif "laser_pointer" in name:
        light = 7
        sounds = "minecraft:iron_block"
        occludes = False
    elif "nameplate" in name or "handle" in name:
        hardness = 0.8
        resistance = 2.0
        requires_tool = False
        occludes = False
        sounds = "minecraft:copper_block" if "copper" in name else "minecraft:iron_block"
    elif "sensor" in name or "receiver" in name or "throttle" in name or "rope" in name:
        hardness = 1.2
        resistance = 4.0
        requires_tool = False
        sounds = "minecraft:oak_planks" if "rope" in name else "minecraft:iron_block"
    elif ns == "offroad":
        hardness = 2.5
        resistance = 8.0
        sounds = "minecraft:iron_block"

    props: dict[str, Any] = {
        "hardness": hardness,
        "explosion_resistance": resistance,
        "sounds": sounds,
        "requires_tool": requires_tool,
        "occludes": occludes,
    }
    if light > 0:
        props["light"] = light

    return {
        "template": template,
        "item": has_item,
        "properties": props,
    }


def item_template(ns: str, name: str) -> str:
    if name == "aviators_goggles":
        return "minecraft:iron_helmet"
    if name == "levitite_blend_bucket":
        return "minecraft:water_bucket"
    if name == "music_disc_cloud_skipper":
        return "minecraft:music_disc_cat"
    if name == "creative_physics_staff":
        return "minecraft:blaze_rod"
    if name == "honey_glue":
        return "minecraft:honey_bottle"
    if name == "end_stone_powder":
        return "minecraft:glowstone_dust"
    if "tire" in name:
        return "minecraft:iron_ingot"
    return "minecraft:paper"


def write_json(path: Path, data: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def convert_ingredient_26(ing: Any) -> str | None:
    """Convert a 1.21.1 recipe ingredient object to Horizon 26.4.1 flat string."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            tag = ing["tag"]
            # Inline verified common tags (c:dyes/*, c:nuggets/*, c:strings, etc.)
            if tag in COMMON_TAG_INLINE:
                return COMMON_TAG_INLINE[tag]
            if tag.startswith("c:dyes/"):
                dye = tag.split("/", 1)[1]
                if dye in DYE_COLORS:
                    return f"minecraft:{dye}_dye"
            return "#" + tag
    return None


def is_valid_ref(ref: str, valid_mod_ids: set[str]) -> bool:
    if ref.startswith("#"):
        ns = ref[1:].split(":", 1)[0]
        return ns in ("minecraft",)
    ns = ref.split(":", 1)[0]
    return ns == "minecraft" or ref in valid_mod_ids


def convert_recipe_26(obj: dict[str, Any], valid_mod_ids: set[str]) -> dict[str, Any] | None:
    rtype = obj.get("type", "")
    if rtype not in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless"):
        return None
    if obj.get("neoforge:conditions"):
        return None
    result = obj.get("result")
    if not isinstance(result, dict):
        return None
    rid = result.get("id", "")
    if rid not in valid_mod_ids:
        return None

    out: dict[str, Any] = {
        "type": rtype,
        "category": obj.get("category", "misc"),
    }
    if "group" in obj:
        out["group"] = obj["group"]

    if rtype == "minecraft:crafting_shaped":
        key_in = obj.get("key", {})
        key_out: dict[str, str] = {}
        for k, v in key_in.items():
            conv = convert_ingredient_26(v)
            if not conv or not is_valid_ref(conv, valid_mod_ids):
                return None
            key_out[k] = conv
        out["key"] = key_out
        out["pattern"] = obj.get("pattern", [])
    else:
        ings_out: list[str] = []
        for v in obj.get("ingredients", []):
            conv = convert_ingredient_26(v)
            if not conv or not is_valid_ref(conv, valid_mod_ids):
                return None
            ings_out.append(conv)
        if not ings_out:
            return None
        out["ingredients"] = ings_out

    res_out: dict[str, Any] = {"id": rid}
    count = result.get("count", 1)
    if count and count != 1:
        res_out["count"] = count
    out["result"] = res_out
    return out


def discover_blocks_from_jar(jar_path: Path) -> dict[str, list[str]]:
    """Read block IDs from MIT-licensed loot_table/blocks and blockstate names only (NO assets copied!)."""
    blocks: dict[str, set[str]] = {"aeronautics": set(), "offroad": set(), "simulated": set()}
    with zipfile.ZipFile(jar_path) as outer:
        for jn in sorted(n for n in outer.namelist() if n.endswith(".jar")):
            ns = "aeronautics" if "aeronautics" in jn else ("offroad" if "offroad" in jn else "simulated")
            with zipfile.ZipFile(io.BytesIO(outer.read(jn))) as inner:
                for n in inner.namelist():
                    if n.startswith(f"data/{ns}/loot_table/blocks/") and n.endswith(".json"):
                        blocks[ns].add(Path(n).stem)
                    elif n.startswith(f"assets/{ns}/blockstates/") and n.endswith(".json"):
                        # Only reading the filename stem (identifier), never file content!
                        blocks[ns].add(Path(n).stem)
    return {ns: sorted(vals) for ns, vals in blocks.items()}


def discover_block_drops_from_jar(jar_path: Path, valid_mod_ids: set[str]) -> dict[tuple[str, str], str]:
    """Read MIT-licensed block loot table primary drop IDs (skipping absent foreign items)."""
    drops: dict[tuple[str, str], str] = {}
    with zipfile.ZipFile(jar_path) as outer:
        for jn in sorted(n for n in outer.namelist() if n.endswith(".jar")):
            ns = "aeronautics" if "aeronautics" in jn else ("offroad" if "offroad" in jn else "simulated")
            with zipfile.ZipFile(io.BytesIO(outer.read(jn))) as inner:
                for n in sorted(inner.namelist()):
                    if not (n.startswith(f"data/{ns}/loot_table/blocks/") and n.endswith(".json")):
                        continue
                    stem = Path(n).stem
                    try:
                        obj = json.loads(inner.read(n).decode("utf-8"))
                    except Exception:
                        continue
                    for pool in obj.get("pools", []):
                        for entry in pool.get("entries", []):
                            if entry.get("type") == "minecraft:item":
                                item_id = entry.get("name", "")
                                if item_id == "minecraft:air" or item_id.startswith("minecraft:") or item_id in valid_mod_ids:
                                    drops.setdefault((ns, stem), item_id)
                                    break
                        if (ns, stem) in drops:
                            break
    return drops


def convert_advancement_26(ns: str, stem: str, obj: dict[str, Any], valid_mod_ids: set[str], lang_out: dict[str, str]) -> dict[str, Any] | None:
    """Convert MIT-licensed advancement JSON to MC 26.4.1 schema with clean-room lang strings."""
    criteria_out: dict[str, Any] = {}
    for ck, cv in (obj.get("criteria") or {}).items():
        if not isinstance(cv, dict):
            continue
        trig = str(cv.get("trigger", ""))
        if trig == "minecraft:inventory_changed":
            cond_in = cv.get("conditions")
            if isinstance(cond_in, dict) and isinstance(cond_in.get("items"), list):
                kept_items = []
                valid = True
                for item_pred in cond_in["items"]:
                    it = item_pred.get("items") if isinstance(item_pred, dict) else None
                    if isinstance(it, str) and (it.startswith("minecraft:") or it in valid_mod_ids):
                        kept_items.append({"items": it})
                    elif isinstance(it, str) and it.startswith("#") and it[1:] in COMMON_TAG_INLINE:
                        kept_items.append({"items": COMMON_TAG_INLINE[it[1:]]})
                    else:
                        valid = False
                if valid and kept_items:
                    criteria_out[ck] = {"trigger": trig, "conditions": {"items": kept_items}}
                else:
                    criteria_out[ck] = {"trigger": "minecraft:impossible"}
            else:
                criteria_out[ck] = {"trigger": trig}
        elif trig == "minecraft:placed_block":
            cond_in = cv.get("conditions") or {}
            block_id = None
            loc = cond_in.get("location")
            if isinstance(loc, list):
                for entry in loc:
                    if isinstance(entry, dict) and isinstance(entry.get("block"), str):
                        block_id = entry["block"]
                        break
            elif isinstance(loc, dict) and isinstance(loc.get("blocks"), str):
                block_id = loc["blocks"]
            if block_id and (block_id.startswith("minecraft:") or block_id in valid_mod_ids):
                criteria_out[ck] = {
                    "trigger": "minecraft:placed_block",
                    "conditions": {
                        "location": {
                            "type": "minecraft:match_block",
                            "blocks": block_id,
                        }
                    },
                }
            else:
                criteria_out[ck] = {"trigger": "minecraft:impossible"}
        else:
            # Custom NeoForge/mod triggers map cleanly to minecraft:impossible in Horizon 26.4.1
            criteria_out[ck] = {"trigger": "minecraft:impossible"}

    if not criteria_out:
        criteria_out["0"] = {"trigger": "minecraft:impossible"}

    display_in = obj.get("display") or {}
    icon_id = (display_in.get("icon") or {}).get("id", "minecraft:iron_block")
    if icon_id not in valid_mod_ids and not icon_id.startswith("minecraft:"):
        icon_id = "minecraft:iron_block"

    title_key = f"advancement.{ns}.{stem}"
    desc_key = f"advancement.{ns}.{stem}.desc"
    clean_title = human_name(stem)
    lang_out[title_key] = clean_title
    lang_out[desc_key] = f"Create Aeronautics milestone: {clean_title}."

    display_out: dict[str, Any] = {
        "icon": {"id": icon_id},
        "title": {"translate": title_key},
        "description": {"translate": desc_key},
    }
    if "frame" in display_in:
        display_out["frame"] = display_in["frame"]
    if "show_toast" in display_in:
        display_out["show_toast"] = bool(display_in["show_toast"])
    if "announce_to_chat" in display_in:
        display_out["announce_to_chat"] = bool(display_in["announce_to_chat"])
    if "hidden" in display_in:
        display_out["hidden"] = bool(display_in["hidden"])
    if "background" in display_in:
        display_out["background"] = "minecraft:gui/advancements/backgrounds/stone"

    out: dict[str, Any] = {"display": display_out, "criteria": criteria_out}
    if "parent" in obj and isinstance(obj["parent"], str):
        p = obj["parent"]
        if p.split(":", 1)[0] in ("aeronautics", "offroad", "simulated", "minecraft"):
            out["parent"] = p
    if "requirements" in obj and isinstance(obj["requirements"], list):
        out["requirements"] = obj["requirements"]
    return out


def main() -> None:
    if not JAR_PATH.exists():
        raise FileNotFoundError(f"Source jar not found: {JAR_PATH}")

    # Keep upstream MIT/ARR license notice
    with zipfile.ZipFile(JAR_PATH) as outer:
        if "LICENSE.md" in outer.namelist():
            (PORT_DIR / "UPSTREAM-LICENSE.md").write_bytes(outer.read("LICENSE.md"))

    # Clean previous generated assets & data
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)

    blocks_by_ns = discover_blocks_from_jar(JAR_PATH)
    valid_mod_ids: set[str] = set()
    for ns, blks in blocks_by_ns.items():
        for b in blks:
            valid_mod_ids.add(f"{ns}:{b}")
    for ns, items in EXTRA_ITEMS.items():
        for it in items:
            valid_mod_ids.add(f"{ns}:{it}")
    upstream_drops = discover_block_drops_from_jar(JAR_PATH, valid_mod_ids)

    total_blocks = 0
    total_items = 0
    total_loot = 0
    total_textures = 0
    total_advancements = 0

    for ns in ("aeronautics", "offroad", "simulated"):
        lang: dict[str, str] = {}

        # 1. Blocks
        for b in blocks_by_ns[ns]:
            total_blocks += 1
            bdef = block_props(ns, b)
            write_json(MOD_DIR / "data" / ns / "horizon" / "block" / f"{b}.json", bdef)

            # Procedural texture
            write_png(MOD_DIR / "assets" / ns / "textures" / "block" / f"{b}.png", make_texture(b, is_item=False))
            total_textures += 1

            # Blockstate & cube model
            write_json(
                MOD_DIR / "assets" / ns / "blockstates" / f"{b}.json",
                {"variants": {"": {"model": f"{ns}:block/{b}"}}},
            )
            write_json(
                MOD_DIR / "assets" / ns / "models" / "block" / f"{b}.json",
                {"parent": "minecraft:block/cube_all", "textures": {"all": f"{ns}:block/{b}"}},
            )

            # Block item model + 26.4.1 item definition
            if bdef["item"]:
                write_json(
                    MOD_DIR / "assets" / ns / "models" / "item" / f"{b}.json",
                    {"parent": f"{ns}:block/{b}"},
                )
                write_json(
                    MOD_DIR / "assets" / ns / "items" / f"{b}.json",
                    {"model": {"type": "minecraft:model", "model": f"{ns}:item/{b}"}},
                )

            # 26.4.1 block loot table (honoring exact upstream primary drop)
            if (ns, b) not in NO_SELF_DROP_BLOCKS:
                drop_id = upstream_drops.get((ns, b), f"{ns}:{b}")
                write_json(
                    MOD_DIR / "data" / ns / "loot_table" / "blocks" / f"{b}.json",
                    {
                        "type": "minecraft:block",
                        "pools": [
                            {
                                "rolls": 1,
                                "condition": {"type": "minecraft:survives_explosion"},
                                "entries": [{"type": "minecraft:item", "name": drop_id}],
                            }
                        ],
                        "random_sequence": f"{ns}:blocks/{b}",
                    },
                )
                total_loot += 1

            lang[f"block.{ns}.{b}"] = human_name(b)

        # 2. Standalone items
        for it in EXTRA_ITEMS[ns]:
            total_items += 1
            write_json(
                MOD_DIR / "data" / ns / "horizon" / "item" / f"{it}.json",
                {"template": item_template(ns, it)},
            )
            write_png(MOD_DIR / "assets" / ns / "textures" / "item" / f"{it}.png", make_texture(it, is_item=True))
            total_textures += 1
            write_json(
                MOD_DIR / "assets" / ns / "models" / "item" / f"{it}.json",
                {"parent": "minecraft:item/generated", "textures": {"layer0": f"{ns}:item/{it}"}},
            )
            write_json(
                MOD_DIR / "assets" / ns / "items" / f"{it}.json",
                {"model": {"type": "minecraft:model", "model": f"{ns}:item/{it}"}},
            )
            lang[f"item.{ns}.{it}"] = human_name(it)

        # 2b. Convert MIT-licensed non-recipe advancements (26.4.1 schema) with clean-room lang
        with zipfile.ZipFile(JAR_PATH) as outer:
            for jn in sorted(n for n in outer.namelist() if n.endswith(".jar")):
                jns = "aeronautics" if "aeronautics" in jn else ("offroad" if "offroad" in jn else "simulated")
                if jns != ns:
                    continue
                with zipfile.ZipFile(io.BytesIO(outer.read(jn))) as inner:
                    for n in sorted(inner.namelist()):
                        if not (n.startswith(f"data/{ns}/advancement/") and n.endswith(".json") and "/recipes/" not in n):
                            continue
                        try:
                            obj = json.loads(inner.read(n).decode("utf-8"))
                        except Exception:
                            continue
                        stem = Path(n).stem
                        adv = convert_advancement_26(ns, stem, obj, valid_mod_ids, lang)
                        if adv is not None:
                            write_json(MOD_DIR / "data" / ns / "advancement" / f"{stem}.json", adv)
                            total_advancements += 1

        write_json(MOD_DIR / "assets" / ns / "lang" / "en_us.json", lang)

    # 3. Convert MIT-licensed vanilla-clean crafting recipes (26.4.1 format)
    recipes_kept = 0
    recipes_skipped = 0
    with zipfile.ZipFile(JAR_PATH) as outer:
        for jn in sorted(n for n in outer.namelist() if n.endswith(".jar")):
            ns = "aeronautics" if "aeronautics" in jn else ("offroad" if "offroad" in jn else "simulated")
            with zipfile.ZipFile(io.BytesIO(outer.read(jn))) as inner:
                for n in sorted(inner.namelist()):
                    if not (n.startswith(f"data/{ns}/recipe/") and n.endswith(".json")):
                        continue
                    try:
                        obj = json.loads(inner.read(n).decode("utf-8"))
                    except Exception:
                        recipes_skipped += 1
                        continue
                    conv = convert_recipe_26(obj, valid_mod_ids)
                    if conv is None:
                        recipes_skipped += 1
                        continue
                    rel = n.split(f"data/{ns}/recipe/", 1)[1]
                    write_json(MOD_DIR / "data" / ns / "recipe" / rel, conv)
                    recipes_kept += 1

    # 4. Write clean MIT-licensed tag files (stripped of absent external mod ids; standard c:* inlined)
    #    Also merge all data/minecraft/tags/* across the three nested jars (skipping world_preset).
    tags_kept = 0
    mc_tags: dict[str, set[str]] = {}
    with zipfile.ZipFile(JAR_PATH) as outer:
        for jn in sorted(n for n in outer.namelist() if n.endswith(".jar")):
            ns = "aeronautics" if "aeronautics" in jn else ("offroad" if "offroad" in jn else "simulated")
            with zipfile.ZipFile(io.BytesIO(outer.read(jn))) as inner:
                for n in sorted(inner.namelist()):
                    if not n.endswith(".json"):
                        continue
                    if n.startswith("data/minecraft/tags/"):
                        if "/tags/worldgen/" in n:
                            continue
                        try:
                            obj = json.loads(inner.read(n).decode("utf-8"))
                        except Exception:
                            continue
                        rel = n.split("data/minecraft/tags/", 1)[1]
                        bucket = mc_tags.setdefault(rel, set())
                        for entry in obj.get("values", []):
                            eid = entry if isinstance(entry, str) else (entry.get("id", "") if isinstance(entry, dict) else "")
                            if not eid:
                                continue
                            clean = eid.lstrip("#")
                            if clean.split(":", 1)[0] in ("minecraft", "aeronautics", "offroad", "simulated") or clean in valid_mod_ids:
                                bucket.add(eid)
                        continue
                    if not n.startswith(f"data/{ns}/tags/"):
                        continue
                    if "/tags/entity_type/" in n or "/tags/map_decoration_type/" in n:
                        continue
                    try:
                        obj = json.loads(inner.read(n).decode("utf-8"))
                    except Exception:
                        continue
                    vals: list[str] = []
                    for entry in obj.get("values", []):
                        eid = entry if isinstance(entry, str) else (entry.get("id", "") if isinstance(entry, dict) else "")
                        if not eid:
                            continue
                        clean = eid.lstrip("#")
                        if eid.startswith("#") and clean in COMMON_TAG_INLINE:
                            vals.append(COMMON_TAG_INLINE[clean])
                        elif clean.split(":", 1)[0] in ("minecraft", ns) or clean in valid_mod_ids:
                            vals.append(eid)
                    deduped = list(dict.fromkeys(vals))
                    if deduped:
                        rel = n.split(f"data/{ns}/tags/", 1)[1]
                        write_json(MOD_DIR / "data" / ns / "tags" / rel, {"replace": False, "values": deduped})
                        tags_kept += 1

    for rel, vals in sorted(mc_tags.items()):
        if vals:
            write_json(MOD_DIR / "data" / "minecraft" / "tags" / rel, {"replace": False, "values": sorted(vals)})
            tags_kept += 1

    print(
        f"[ARR_USE_JAR clean-room] blocks={total_blocks} items={total_items} "
        f"textures={total_textures} loot_tables={total_loot} advancements={total_advancements} "
        f"recipes_kept={recipes_kept} recipes_skipped={recipes_skipped} tags={tags_kept}"
    )


if __name__ == "__main__":
    main()
