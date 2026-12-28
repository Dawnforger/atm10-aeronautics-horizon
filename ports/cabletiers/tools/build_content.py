#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Cable Tiers from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license, Ultramega).
- Extracts Cable Tiers' own textures, models, blockstates, lang, tags, loot tables, advancements, and recipes.
- Normalizes MC 1.21.1 data to Horizon 26.4.1:
  * Generates `data/cabletiers/horizon/block/<id>.json` for all 388 blocks (7 types x 4 tiers, 16 dye colors where colorable).
  * Generates `data/cabletiers/horizon/creative_tab/cabletiers.json`.
  * Generates `assets/cabletiers/items/<id>.json` item model definitions for all 388 blocks.
  * Rewrites `cabletiers:<tier>_disk_interface` custom NeoForge model loaders to standard parent models.
  * Rewrites `refinedstorage:block/*` references in extracted assets to clean-room self-contained `cabletiers:block/compat/*` assets generated here so Cable Tiers loads cleanly even standalone.
  * Converts recipe ingredients from 1.21.1 objects to 26.4.1 compact strings, maps `c:dyes/<color>` to `minecraft:<color>_dye`, strips `neoforge:conditions`.
  * Copies `data/minecraft/tags/block/mineable/pickaxe.json` and converts loot tables.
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

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/cabletiers-neoforge-1.21.1-0.6.15.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "cabletiers"

TIERS = ["elite", "ultra", "mega", "creative"]
TYPES = [
    "importer",
    "exporter",
    "destructor",
    "constructor",
    "disk_interface",
    "autocrafter",
    "interface",
]
COLORS = [
    "white", "orange", "magenta", "light_blue",
    "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue",
    "brown", "green", "red", "black",
]
COLOR_RGB = {
    "white": (240, 240, 240),
    "orange": (242, 130, 48),
    "magenta": (199, 78, 189),
    "light_blue": (58, 179, 218),
    "yellow": (254, 216, 61),
    "lime": (128, 199, 31),
    "pink": (243, 139, 170),
    "gray": (71, 79, 82),
    "light_gray": (157, 157, 151),
    "cyan": (22, 156, 156),
    "purple": (137, 50, 184),
    "blue": (60, 68, 170),
    "brown": (131, 84, 50),
    "green": (94, 124, 22),
    "red": (176, 46, 38),
    "black": (29, 29, 33),
}

DEFAULT_COLOR = {
    "importer": "gray",
    "exporter": "gray",
    "destructor": "gray",
    "constructor": "gray",
    "disk_interface": "light_blue",
    "autocrafter": "light_blue",
    "interface": None,
}

DIRS = ["north", "south", "east", "west", "up", "down"]


def block_id(tier: str, ctype: str, color: str | None) -> str:
    default = DEFAULT_COLOR[ctype]
    if default is None or color is None or color == default:
        return f"{tier}_{ctype}"
    return f"{color}_{tier}_{ctype}"


def all_blocks() -> list[tuple[str, str, str, str | None]]:
    out = []
    for ctype in TYPES:
        default = DEFAULT_COLOR[ctype]
        for tier in TIERS:
            if default is None:
                out.append((block_id(tier, ctype, None), tier, ctype, None))
            else:
                # Default color first for creative tab ergonomics
                out.append((block_id(tier, ctype, default), tier, ctype, default))
                for color in COLORS:
                    if color != default:
                        out.append((block_id(tier, ctype, color), tier, ctype, color))
    return out


def encode_png(width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> bytes:
    """Pure-stdlib RGBA PNG encoder for clean-room procedural compat textures."""
    def chunk(ctype: bytes, data: bytes) -> bytes:
        c = ctype + data
        return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c) & 0xFFFFFFFF)

    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for x in range(width):
            r, g, b, a = pixels[y * width + x]
            raw.extend((r, g, b, a))
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def write_png(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(encode_png(width, height, pixels))


def make_compat_cable_tex(rgb: tuple[int, int, int]) -> list[tuple[int, int, int, int]]:
    r, g, b = rgb
    px = []
    for y in range(16):
        for x in range(16):
            border = x in (0, 15) or y in (0, 15)
            inner = 5 <= x <= 10 and 5 <= y <= 10
            if border:
                px.append((max(0, r - 45), max(0, g - 45), max(0, b - 45), 255))
            elif inner:
                px.append((min(255, r + 28), min(255, g + 28), min(255, b + 28), 255))
            else:
                px.append((r, g, b, 255))
    return px


def make_cutout_tex(rgb: tuple[int, int, int], active: bool) -> list[tuple[int, int, int, int]]:
    r, g, b = rgb
    px = []
    for y in range(16):
        for x in range(16):
            ring = (x in (3, 12) and 3 <= y <= 12) or (y in (3, 12) and 3 <= x <= 12)
            dot = 6 <= x <= 9 and 6 <= y <= 9
            if ring or (active and dot):
                px.append((r, g, b, 255))
            else:
                px.append((0, 0, 0, 0))
    return px


def make_front_tex(accent: tuple[int, int, int]) -> list[tuple[int, int, int, int]]:
    ar, ag, ab = accent
    px = []
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px.append((58, 62, 70, 255))
            elif x in (2, 13) or y in (2, 13):
                px.append((ar, ag, ab, 255))
            elif 5 <= x <= 10 and 5 <= y <= 10:
                px.append((34, 38, 44, 255))
            else:
                px.append((118, 124, 132, 255))
    return px


def generate_compat_assets(mod_dir: Path) -> int:
    """Create clean-room procedural assets replacing external `refinedstorage:block/*` refs."""
    base_tex = mod_dir / "assets" / NS / "textures" / "block" / "compat"
    base_mod = mod_dir / "assets" / NS / "models" / "block" / "compat"
    count = 0

    for color in COLORS:
        rgb = COLOR_RGB[color]
        # Cable core texture & 4x4x4 centered cube model
        write_png(base_tex / "cable" / f"{color}.png", 16, 16, make_compat_cable_tex(rgb))
        cc.write_json(base_mod / "cable" / f"{color}.json", {
            "textures": {
                "cable": f"{NS}:block/compat/cable/{color}",
                "particle": f"{NS}:block/compat/cable/{color}",
            },
            "elements": [
                {
                    "from": [6, 6, 6],
                    "to": [10, 10, 10],
                    "faces": {
                        d: {"uv": [6, 6, 10, 10], "texture": "#cable"}
                        for d in DIRS
                    },
                }
            ],
        })
        # Disk interface cutout texture
        write_png(base_tex / "disk_interface" / "cutouts" / f"{color}.png", 16, 16, make_cutout_tex(rgb, True))
        count += 3

    write_png(base_tex / "disk_interface" / "cutouts" / "inactive.png", 16, 16, make_cutout_tex((70, 74, 82), False))
    write_png(base_tex / "constructor" / "front.png", 16, 16, make_front_tex((92, 168, 224)))
    write_png(base_tex / "constructor" / "cutouts" / "active.png", 16, 16, make_cutout_tex((72, 214, 255), True))
    write_png(base_tex / "constructor" / "cutouts" / "inactive.png", 16, 16, make_cutout_tex((68, 72, 80), False))
    write_png(base_tex / "destructor" / "front.png", 16, 16, make_front_tex((224, 128, 72)))
    write_png(base_tex / "destructor" / "cutouts" / "active.png", 16, 16, make_cutout_tex((255, 160, 72), True))
    write_png(base_tex / "destructor" / "cutouts" / "inactive.png", 16, 16, make_cutout_tex((68, 72, 80), False))
    count += 7

    # Parent cube models with north cutout overlay
    cutout_parent = {
        "parent": "minecraft:block/block",
        "elements": [
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": {
                    "down": {"texture": "#down", "cullface": "down"},
                    "up": {"texture": "#up", "cullface": "up"},
                    "north": {"texture": "#north", "cullface": "north"},
                    "south": {"texture": "#south", "cullface": "south"},
                    "west": {"texture": "#west", "cullface": "west"},
                    "east": {"texture": "#east", "cullface": "east"},
                },
            },
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": {
                    "north": {"texture": "#cutout", "cullface": "north"},
                },
            },
        ],
    }
    cc.write_json(base_mod / "emissive_north_cutout.json", cutout_parent)
    cc.write_json(base_mod / "north_cutout.json", cutout_parent)
    count += 2
    return count


def rewrite_refinedstorage_refs(obj: object) -> object:
    if isinstance(obj, str):
        return obj.replace("refinedstorage:block/", f"{NS}:block/compat/")
    if isinstance(obj, list):
        return [rewrite_refinedstorage_refs(x) for x in obj]
    if isinstance(obj, dict):
        return {k: rewrite_refinedstorage_refs(v) for k, v in obj.items()}
    return obj


def convert_ingredient_26(ing: object) -> object:
    if isinstance(ing, str):
        if ing.startswith("#c:dyes/"):
            color = ing.split("/", 1)[1]
            return f"minecraft:{color}_dye"
        return ing
    if isinstance(ing, list):
        return [convert_ingredient_26(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            tag = ing["tag"]
            if tag.startswith("c:dyes/"):
                color = tag.split("/", 1)[1]
                return f"minecraft:{color}_dye"
            return f"#{tag}"
    return ing


def convert_recipe_26(recipe: dict) -> dict:
    out = dict(recipe)
    rtype = out.get("type", "")
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: convert_ingredient_26(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [convert_ingredient_26(v) for v in out["ingredients"]]
    return out


def write_horizon_block_def(mod_dir: Path, bid: str, ctype: str) -> None:
    is_cable_part = ctype in ("importer", "exporter", "destructor", "constructor")
    has_active = ctype in ("autocrafter", "constructor", "destructor", "interface")
    has_direction = ctype in ("autocrafter", "constructor", "destructor", "importer", "exporter")

    spec: dict = {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 1.5 if is_cable_part else 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": not is_cable_part,
        },
    }
    state_props: dict = {}
    defaults: dict = {}
    if has_active:
        state_props["active"] = {"type": "boolean"}
        defaults["active"] = "false"
    if has_direction:
        state_props["direction"] = {"type": "enum", "values": DIRS}
        defaults["direction"] = "north"
    if state_props:
        spec["state_properties"] = state_props
        spec["default_state"] = defaults

    cc.write_json(mod_dir / "data" / NS / "horizon" / "block" / f"{bid}.json", spec)


def main() -> None:
    # Clean previously generated directories for deterministic rebuilds
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    # 1. Extract and normalize cabletiers data
    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, [NS], convert_loot=True)

    # Convert recipes to Horizon 26.4.1 compact string ingredients & vanilla dye ids
    recipe_dir = MOD_DIR / "data" / NS / "recipe"
    converted_recipes = 0
    if recipe_dir.exists():
        for rf in sorted(recipe_dir.rglob("*.json")):
            obj = json.loads(rf.read_text(encoding="utf-8"))
            if isinstance(obj, dict):
                cc.write_json(rf, convert_recipe_26(obj))
                converted_recipes += 1

    # Copy minecraft pickaxe tag from source jar
    with zipfile.ZipFile(JAR_PATH) as z:
        pickaxe_tag = "data/minecraft/tags/block/mineable/pickaxe.json"
        if pickaxe_tag in z.namelist():
            dest = MOD_DIR / pickaxe_tag
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(z.read(pickaxe_tag))

    # 2. Extract cabletiers assets (MIT)
    extracted_assets = cc.extract_assets(JAR_PATH, MOD_DIR, [NS])

    # Fix custom NeoForge model loaders on disk interfaces & rewrite refinedstorage refs
    rewritten_models = 0
    assets_root = MOD_DIR / "assets" / NS
    for jf in sorted(assets_root.rglob("*.json")):
        obj = json.loads(jf.read_text(encoding="utf-8"))
        if isinstance(obj, dict) and isinstance(obj.get("loader"), str) and obj["loader"].endswith("_disk_interface"):
            tier = obj["tier"]
            color = obj["color"]
            if "models/item/" in jf.as_posix():
                obj = {"parent": f"{NS}:block/{tier}_disk_interface/base_{color}"}
            else:
                obj = {"parent": f"{NS}:block/{tier}_disk_interface/base_{color}"}
            rewritten_models += 1
        obj = rewrite_refinedstorage_refs(obj)
        cc.write_json(jf, obj)

    # Generate clean-room compat textures & models replacing refinedstorage:* refs
    compat_count = generate_compat_assets(MOD_DIR)

    # 3. Declare all 388 Horizon blocks & their 26.4.1 item model definitions + creative tab
    blocks = all_blocks()
    assert len(blocks) == 388, f"expected 388 blocks, got {len(blocks)}"
    for bid, tier, ctype, color in blocks:
        write_horizon_block_def(MOD_DIR, bid, ctype)
        # Item model definition (assets/cabletiers/items/<id>.json)
        cc.write_item_definition(MOD_DIR, NS, bid, f"{NS}:item/{bid}")

    # Creative mode tab with all 388 items (28 base blocks first)
    tab_items = [f"{NS}:{bid}" for bid, tier, ctype, color in blocks if color is None or color == DEFAULT_COLOR[ctype]]
    tab_items += [f"{NS}:{bid}" for bid, tier, ctype, color in blocks if color is not None and color != DEFAULT_COLOR[ctype]]
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json", {
        "title": "mod.cabletiers",
        "icon": f"{NS}:mega_exporter",
        "items": tab_items,
    })

    # Add friendly itemGroup/item lang keys alongside upstream en_us.json
    en_us_path = assets_root / "lang" / "en_us.json"
    if en_us_path.exists():
        lang = json.loads(en_us_path.read_text(encoding="utf-8"))
        # Ensure all 388 colored blocks have readable names if upstream only defines base 28
        for bid, tier, ctype, color in blocks:
            key = f"block.{NS}.{bid}"
            if key not in lang:
                base_name = lang.get(f"block.{NS}.{tier}_{ctype}", f"{tier.title()} {ctype.replace('_', ' ').title()}")
                if color is not None and color != DEFAULT_COLOR[ctype]:
                    color_name = color.replace("_", " ").title()
                    lang[key] = f"{color_name} {base_name}"
                else:
                    lang[key] = base_name
        cc.write_json(en_us_path, lang)

    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    print(
        f"[PERMISSIVE] blocks={len(blocks)} data={counts} recipes_26={converted_recipes} "
        f"assets={extracted_assets} disk_models_fixed={rewritten_models} compat_assets={compat_count}"
    )


if __name__ == "__main__":
    main()
