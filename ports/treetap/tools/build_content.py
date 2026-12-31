#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content & procedural assets for Tree Tap (`treetap`).

Asset policy: CLEAN_ROOM_ORIGINAL
STRICTLY CLEAN-ROOM: This script NEVER copies textures, models, sounds, or lang files
from the upstream jar. Every asset under `mod/assets/treetap/` is procedurally generated
here, and every declaration under `mod/data/` is authored clean-room in Horizon 26.4.1 format.
"""
from __future__ import annotations

import json
import math
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "treetap"


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write a clean-room RGBA PNG using only Python stdlib (struct + zlib)."""
    assert len(pixels) == width * height
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((max(0, min(255, r)), max(0, min(255, g)), max(0, min(255, b)), max(0, min(255, a))))

    def chunk(tag: bytes, payload: bytes) -> bytes:
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def _shade(rgb: tuple[int, int, int], factor: float, alpha: int = 255) -> tuple[int, int, int, int]:
    return (
        max(0, min(255, int(round(rgb[0] * factor)))),
        max(0, min(255, int(round(rgb[1] * factor)))),
        max(0, min(255, int(round(rgb[2] * factor)))),
        alpha,
    )


def _hash2(x: int, y: int, seed: int) -> float:
    n = (x * 374761393 + y * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFF) / 255.0


def generate_textures() -> None:
    tex_dir = MOD_DIR / "assets" / NS / "textures" / "block"

    # 1. Clean-room brushed copper tap texture (16x16)
    copper_base = (196, 118, 79)
    copper_dark = (128, 68, 43)
    copper_light = (232, 165, 118)
    tap_px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            n = (_hash2(x, y, 1) - 0.5) * 0.14
            # Horizontal brushed highlight ridge along spout + oxidized rim corners
            band = 0.08 * math.sin((y / 16.0) * math.pi * 2.0)
            if x in (0, 15) or y in (0, 15):
                c = _shade(copper_dark, 0.92 + n)
            elif y in (2, 3, 9, 10) and 2 <= x <= 13:
                c = _shade(copper_light, 0.96 + n + band * 0.5)
            elif (x in (3, 12) and y in (4, 11)):
                c = _shade(copper_dark, 0.78)  # rivets
            else:
                c = _shade(copper_base, 1.0 + n + band)
            tap_px.append(c)
    write_png_rgba(tex_dir / "tap.png", 16, 16, tap_px)

    # 2. Metal sap collector (riveted dark iron pail)
    iron_base = (108, 114, 122)
    iron_rim = (72, 76, 84)
    iron_hi = (158, 164, 174)
    make_bucket_set(tex_dir, "", iron_base, iron_rim, iron_hi, seed=11, vertical_staves=False, has_hoops=True)

    # 3. Wooden sap collector (oak staves + iron hoops)
    wood_base = (162, 128, 79)
    wood_rim = (92, 96, 102)
    wood_hi = (188, 154, 102)
    make_bucket_set(tex_dir, "wooden_", wood_base, wood_rim, wood_hi, seed=23, vertical_staves=True, has_hoops=True)

    # 4. Ceramic sap collector (warm terracotta glazed crock)
    clay_base = (184, 106, 78)
    clay_rim = (132, 70, 50)
    clay_hi = (214, 146, 112)
    make_bucket_set(tex_dir, "ceramic_", clay_base, clay_rim, clay_hi, seed=37, vertical_staves=False, has_hoops=False)


def make_bucket_set(
    tex_dir: Path,
    prefix: str,
    base: tuple[int, int, int],
    rim: tuple[int, int, int],
    hi: tuple[int, int, int],
    *,
    seed: int,
    vertical_staves: bool,
    has_hoops: bool,
) -> None:
    # Side texture (16x16)
    side: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            n = (_hash2(x, y, seed) - 0.5) * 0.12
            if has_hoops and y in (2, 3, 12, 13):
                rivet = -0.18 if x % 5 == 2 and y in (2, 12) else 0.0
                side.append(_shade(rim, 1.0 + n + rivet))
            elif y == 0:
                side.append(_shade(hi, 0.96 + n))
            elif y == 15:
                side.append(_shade(rim, 0.85 + n))
            else:
                if vertical_staves:
                    seam = -0.18 if x % 4 == 0 else (0.06 if x % 4 == 1 else 0.0)
                    grain = (_hash2(x, y // 2, seed + 5) - 0.5) * 0.08
                    side.append(_shade(base, 1.0 + n + seam + grain))
                else:
                    curve = 0.08 * math.cos(((x - 7.5) / 7.5) * (math.pi / 2.0))
                    side.append(_shade(base, 0.96 + n + curve))
    write_png_rgba(tex_dir / f"{prefix}bucket_side.png", 16, 16, side)

    # Top rim texture (16x16, dark interior center, rim edge)
    top: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            n = (_hash2(x, y, seed + 2) - 0.5) * 0.10
            edge = min(x, y, 15 - x, 15 - y)
            if edge <= 1:
                top.append(_shade(hi, 0.95 + n))
            elif edge == 2:
                top.append(_shade(rim, 0.90 + n))
            else:
                top.append(_shade(base, 0.48 + n))
    write_png_rgba(tex_dir / f"{prefix}bucket_top.png", 16, 16, top)

    # Bottom texture (16x16)
    bottom: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            n = (_hash2(x, y, seed + 3) - 0.5) * 0.10
            edge = min(x, y, 15 - x, 15 - y)
            if edge == 0:
                bottom.append(_shade(rim, 0.85 + n))
            elif vertical_staves and x % 4 == 0:
                bottom.append(_shade(base, 0.72 + n))
            else:
                bottom.append(_shade(base, 0.88 + n))
    write_png_rgba(tex_dir / f"{prefix}bucket_bottom.png", 16, 16, bottom)


def generate_models_and_blockstates() -> None:
    # Blockstates: facing for collectors; facing + attached for tap (all 8 variants!)
    facing_rot = {"north": 0, "east": 90, "south": 180, "west": 270}

    tap_variants = {}
    for facing, y_rot in facing_rot.items():
        for attached in ("false", "true"):
            entry: dict[str, object] = {"model": f"{NS}:block/tap"}
            if y_rot:
                entry["y"] = y_rot
            tap_variants[f"attached={attached},facing={facing}"] = entry
    write_json(MOD_DIR / "assets" / NS / "blockstates" / "tap.json", {"variants": tap_variants})

    for block_name in ("sap_collector", "wooden_sap_collector", "ceramic_sap_collector"):
        variants = {}
        for facing, y_rot in facing_rot.items():
            entry = {"model": f"{NS}:block/{block_name}"}
            if y_rot:
                entry["y"] = y_rot
            variants[f"facing={facing}"] = entry
        write_json(MOD_DIR / "assets" / NS / "blockstates" / f"{block_name}.json", {"variants": variants})

    # Clean-room Tap block model (faces south->north: anchored to Z=16 wall behind it)
    write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "tap.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "tap": f"{NS}:block/tap",
                "particle": "minecraft:block/copper_block",
            },
            "elements": [
                # Wall mounting flange against support block (z=14..16)
                {
                    "from": [6, 5, 14],
                    "to": [10, 9, 16],
                    "faces": {
                        "north": {"uv": [4, 4, 12, 12], "texture": "#tap"},
                        "east": {"uv": [0, 4, 4, 12], "texture": "#tap"},
                        "south": {"uv": [4, 4, 12, 12], "texture": "#tap"},
                        "west": {"uv": [12, 4, 16, 12], "texture": "#tap"},
                        "up": {"uv": [4, 0, 12, 4], "texture": "#tap"},
                        "down": {"uv": [4, 12, 12, 16], "texture": "#tap"},
                    },
                },
                # Horizontal spout barrel
                {
                    "from": [7, 6, 8],
                    "to": [9, 8, 14],
                    "faces": {
                        "north": {"uv": [6, 6, 10, 10], "texture": "#tap"},
                        "east": {"uv": [2, 6, 14, 10], "texture": "#tap"},
                        "west": {"uv": [2, 6, 14, 10], "texture": "#tap"},
                        "up": {"uv": [6, 2, 10, 14], "texture": "#tap"},
                        "down": {"uv": [6, 2, 10, 14], "texture": "#tap"},
                    },
                },
                # Downward drip nozzle
                {
                    "from": [7, 3, 8],
                    "to": [9, 6, 10],
                    "faces": {
                        "north": {"uv": [6, 10, 10, 16], "texture": "#tap"},
                        "east": {"uv": [6, 10, 10, 16], "texture": "#tap"},
                        "south": {"uv": [6, 10, 10, 16], "texture": "#tap"},
                        "west": {"uv": [6, 10, 10, 16], "texture": "#tap"},
                        "down": {"uv": [6, 6, 10, 10], "texture": "#tap"},
                    },
                },
                # Small top handle bar
                {
                    "from": [6, 8.5, 11],
                    "to": [10, 10, 12.5],
                    "faces": {
                        "north": {"uv": [2, 1, 14, 4], "texture": "#tap"},
                        "east": {"uv": [1, 1, 4, 4], "texture": "#tap"},
                        "south": {"uv": [2, 1, 14, 4], "texture": "#tap"},
                        "west": {"uv": [1, 1, 4, 4], "texture": "#tap"},
                        "up": {"uv": [2, 1, 14, 4], "texture": "#tap"},
                        "down": {"uv": [2, 1, 14, 4], "texture": "#tap"},
                    },
                },
            ],
        },
    )

    # Clean-room open-top bucket model (outer x=2.5..13.5, y=4..14, z=5..16; hollow interior!)
    write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "sap_collector.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "side": f"{NS}:block/bucket_side",
                "bottom": f"{NS}:block/bucket_bottom",
                "top": f"{NS}:block/bucket_top",
                "particle": "#side",
            },
            "elements": [
                # Floor slab
                {
                    "from": [2.5, 4, 5],
                    "to": [13.5, 5, 16],
                    "faces": {
                        "north": {"uv": [2, 14, 14, 16], "texture": "#side"},
                        "east": {"uv": [2, 14, 14, 16], "texture": "#side"},
                        "south": {"uv": [2, 14, 14, 16], "texture": "#side"},
                        "west": {"uv": [2, 14, 14, 16], "texture": "#side"},
                        "up": {"uv": [2, 2, 14, 14], "texture": "#bottom"},
                        "down": {"uv": [0, 0, 16, 16], "texture": "#bottom"},
                    },
                },
                # North wall (front)
                {
                    "from": [2.5, 5, 5],
                    "to": [13.5, 14, 6],
                    "faces": {
                        "north": {"uv": [0, 0, 16, 14], "texture": "#side"},
                        "south": {"uv": [0, 0, 16, 14], "texture": "#side"},
                        "west": {"uv": [0, 0, 2, 14], "texture": "#side"},
                        "east": {"uv": [14, 0, 16, 14], "texture": "#side"},
                        "up": {"uv": [0, 0, 16, 2], "texture": "#top"},
                    },
                },
                # South wall (against trunk)
                {
                    "from": [2.5, 5, 15],
                    "to": [13.5, 14, 16],
                    "faces": {
                        "north": {"uv": [0, 0, 16, 14], "texture": "#side"},
                        "south": {"uv": [0, 0, 16, 14], "texture": "#side"},
                        "west": {"uv": [14, 0, 16, 14], "texture": "#side"},
                        "east": {"uv": [0, 0, 2, 14], "texture": "#side"},
                        "up": {"uv": [0, 14, 16, 16], "texture": "#top"},
                    },
                },
                # West wall
                {
                    "from": [2.5, 5, 6],
                    "to": [3.5, 14, 15],
                    "faces": {
                        "west": {"uv": [1, 0, 15, 14], "texture": "#side"},
                        "east": {"uv": [1, 0, 15, 14], "texture": "#side"},
                        "up": {"uv": [0, 2, 2, 14], "texture": "#top"},
                    },
                },
                # East wall
                {
                    "from": [12.5, 5, 6],
                    "to": [13.5, 14, 15],
                    "faces": {
                        "west": {"uv": [1, 0, 15, 14], "texture": "#side"},
                        "east": {"uv": [1, 0, 15, 14], "texture": "#side"},
                        "up": {"uv": [14, 2, 16, 14], "texture": "#top"},
                    },
                },
            ],
        },
    )

    write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "wooden_sap_collector.json",
        {
            "parent": f"{NS}:block/sap_collector",
            "textures": {
                "side": f"{NS}:block/wooden_bucket_side",
                "bottom": f"{NS}:block/wooden_bucket_bottom",
                "top": f"{NS}:block/wooden_bucket_top",
            },
        },
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "ceramic_sap_collector.json",
        {
            "parent": f"{NS}:block/sap_collector",
            "textures": {
                "side": f"{NS}:block/ceramic_bucket_side",
                "bottom": f"{NS}:block/ceramic_bucket_bottom",
                "top": f"{NS}:block/ceramic_bucket_top",
            },
        },
    )

    # Item model + Horizon 26.4.1 item definition
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "tap.json",
        {
            "parent": f"{NS}:block/tap",
            "display": {
                "gui": {"rotation": [28, 225, 0], "translation": [0.5, 2.5, 0], "scale": [1.3, 1.3, 1.3]},
                "ground": {"translation": [0, 3, -2], "scale": [0.85, 0.85, 0.85]},
                "fixed": {"rotation": [0, 180, 0], "translation": [0, 1, 3], "scale": [1.2, 1.2, 1.2]},
                "thirdperson_righthand": {"rotation": [0, -90, 45], "translation": [0, 4, 0.5], "scale": [0.85, 0.85, 0.85]},
                "firstperson_righthand": {"rotation": [0, -90, 20], "translation": [1.2, 3.2, 1.2], "scale": [0.75, 0.75, 0.75]},
            },
        },
    )
    write_json(
        MOD_DIR / "assets" / NS / "items" / "tap.json",
        {"model": {"type": "minecraft:model", "model": f"{NS}:item/tap"}},
    )

    # Clean-room procedural teardrop particle sprite (16x16 white mask for RGB tinting)
    part_dir = MOD_DIR / "assets" / NS / "textures" / "particle"
    drop_px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            dx = (x - 7.5) / 4.2
            if y < 7:
                # Tapered upper stem/tip
                half_w = max(0.0, (y - 1.0) / 6.0) * 1.05
                dist = abs(dx) / max(0.15, half_w) if y >= 2 else 2.0
            else:
                # Rounded lower droplet bulb
                dy = (y - 9.5) / 4.2
                dist = math.sqrt(dx * dx + dy * dy)
            if dist <= 1.0:
                highlight = 1.0 if (x in (6, 7) and y in (8, 9, 10)) else (0.94 - 0.14 * dist)
                v = max(180, min(255, int(round(255 * highlight))))
                drop_px.append((v, v, v, 255))
            else:
                drop_px.append((0, 0, 0, 0))
    write_png_rgba(part_dir / "colored_drip.png", 16, 16, drop_px)
    write_json(
        MOD_DIR / "assets" / NS / "particles" / "colored_drip_particle.json",
        {
            "textures": [f"{NS}:colored_drip"],
            "horizon:behaviour": {
                "velocity": [0.0, 0.0, 0.0],
                "gravity": 0.0,
                "friction": 1.0,
                "lifetime": 20,
                "size": [0.06, 0.06],
                "alpha": [1.0, 1.0],
            },
        },
    )

    # Clean-room lang
    write_json(
        MOD_DIR / "assets" / NS / "lang" / "en_us.json",
        {
            "block.treetap.tap": "Tree Tap",
            "block.treetap.sap_collector": "Sap Collector",
            "block.treetap.wooden_sap_collector": "Wooden Sap Collector",
            "block.treetap.ceramic_sap_collector": "Ceramic Sap Collector",
            "item.treetap.tap.modifier": "Speed modifier: %s",
        },
    )


def generate_data() -> None:
    # Block declarations (Horizon 26.4.1 schema; real block IDs for `sounds`!)
    tap_shapes = {
        "properties": ["facing"],
        "values": {
            "north": [[0.375, 0.1875, 0.5625, 0.625, 0.625, 1.0]],
            "south": [[0.375, 0.1875, 0.0, 0.625, 0.625, 0.4375]],
            "west": [[0.5625, 0.1875, 0.375, 1.0, 0.625, 0.625]],
            "east": [[0.0, 0.1875, 0.375, 0.4375, 0.625, 0.625]],
        },
    }
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "block" / "tap.json",
        {
            "template": "minecraft:copper_block",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:copper_block",
                "requires_tool": True,
                "occludes": False,
            },
            "state_properties": {
                "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
                "attached": {"type": "boolean"},
            },
            "default_state": {"facing": "north", "attached": "false"},
            "shapes": tap_shapes,
        },
    )

    collector_shapes = {
        "properties": ["facing"],
        "values": {
            "north": [[0.15625, 0.25, 0.3125, 0.84375, 0.875, 1.0]],
            "south": [[0.15625, 0.25, 0.0, 0.84375, 0.875, 0.6875]],
            "west": [[0.3125, 0.25, 0.15625, 1.0, 0.875, 0.84375]],
            "east": [[0.0, 0.25, 0.15625, 0.6875, 0.875, 0.84375]],
        },
    }
    for name, template, hardness, blast, sounds, requires_tool, pick_item in [
        ("sap_collector", "minecraft:iron_block", 2.0, 2.0, "minecraft:iron_block", True, "minecraft:bucket"),
        ("wooden_sap_collector", "minecraft:oak_planks", 2.0, 2.0, "minecraft:oak_planks", False, None),
        ("ceramic_sap_collector", "minecraft:terracotta", 1.25, 4.2, "minecraft:terracotta", True, None),
    ]:
        decl: dict[str, object] = {
            "template": template,
            "item": False,
            "properties": {
                "hardness": hardness,
                "explosion_resistance": blast,
                "sounds": sounds,
                "requires_tool": requires_tool,
                "occludes": False,
            },
            "state_properties": {
                "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
            },
            "default_state": {"facing": "north"},
            "shapes": collector_shapes,
        }
        if pick_item:
            decl["pick_item"] = pick_item
        write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json", decl)

    # Loot tables (26.4.1 format, no neoforge:conditions)
    write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / "tap.json",
        {
            "type": "minecraft:block",
            "pools": [
                {"rolls": 1, "entries": [{"type": "minecraft:item", "name": "treetap:tap"}]}
            ],
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / "sap_collector.json",
        {
            "type": "minecraft:block",
            "pools": [
                {"rolls": 1, "entries": [{"type": "minecraft:item", "name": "minecraft:bucket"}]}
            ],
        },
    )

    # Recipes (26.4.1 format)
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "tap.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["## ", "###"],
            "key": {"#": "#c:ingots/copper"},
            "result": {"id": "treetap:tap"},
            "show_notification": True,
        },
    )
    # Active unconditional tap_extract recipe (read by native mod via recipes_of_type)
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "water_from_crying_obsidian.json",
        {
            "type": "treetap:tap_extract",
            "log": {"item": "minecraft:crying_obsidian"},
            "processing_time": 1200,
            "result": {"id": "minecraft:water_bucket"},
            "collect_bucket": True,
            "display_fluid": {"fluid": "minecraft:water"},
        },
    )

    # Tags (only treetap, minecraft mineable, and c:ingots/copper)
    write_json(
        MOD_DIR / "data" / NS / "tags" / "block" / "tappable.json",
        {
            "values": [
                "#minecraft:logs",
                "minecraft:crying_obsidian",
            ]
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "taps.json",
        {"values": ["treetap:tap"]},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "metal_buckets.json",
        {"values": ["minecraft:bucket"]},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "wooden_buckets.json",
        {"values": []},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "ceramic_buckets.json",
        {"values": []},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"values": ["treetap:sap_collector", "treetap:tap"]},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
        {"values": ["treetap:wooden_sap_collector"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "ingots" / "copper.json",
        {"values": ["minecraft:copper_ingot"]},
    )


def main() -> None:
    for sub in (MOD_DIR / "assets", MOD_DIR / "data"):
        if sub.exists():
            shutil.rmtree(sub)
        sub.mkdir(parents=True, exist_ok=True)
    generate_textures()
    generate_models_and_blockstates()
    generate_data()
    asset_count = sum(1 for p in (MOD_DIR / "assets").rglob("*") if p.is_file())
    data_count = sum(1 for p in (MOD_DIR / "data").rglob("*") if p.is_file())
    print(f"[ARR clean-room] Generated {asset_count} procedural assets and {data_count} Horizon 26.4.1 data files.")


if __name__ == "__main__":
    main()
