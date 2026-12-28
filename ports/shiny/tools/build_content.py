#!/usr/bin/env python3
"""Generate clean-room mod/assets and mod/data for Shiny! on Horizon 26.4.1.

Asset policy: ARR_USE_JAR
No textures, models, sounds, or lang files are copied or extracted from the
upstream All Rights Reserved jar. All assets and data files written here are
100% clean-room procedural outputs for Horizon 26.4.1.
"""
from __future__ import annotations

import json
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# 5 shiny bucket items matching ModItems in Shiny! (clean-room definitions).
# Tuple: (item_id, template_item, display_name, mob_primary_rgba, mob_accent_rgba)
SHINY_BUCKETS = [
    (
        "shiny_pufferfish_bucket",
        "minecraft:pufferfish_bucket",
        "Shiny Bucket of Pufferfish",
        (255, 224, 96, 255),
        (255, 160, 48, 255),
    ),
    (
        "shiny_salmon_bucket",
        "minecraft:salmon_bucket",
        "Shiny Bucket of Salmon",
        (255, 210, 110, 255),
        (110, 225, 210, 255),
    ),
    (
        "shiny_cod_bucket",
        "minecraft:cod_bucket",
        "Shiny Bucket of Cod",
        (248, 226, 150, 255),
        (190, 145, 70, 255),
    ),
    (
        "shiny_tropical_fish_bucket",
        "minecraft:tropical_fish_bucket",
        "Shiny Bucket of Tropical Fish",
        (255, 125, 215, 255),
        (255, 238, 120, 255),
    ),
    (
        "shiny_axolotl_bucket",
        "minecraft:axolotl_bucket",
        "Shiny Bucket of Axolotl",
        (255, 240, 155, 255),
        (255, 130, 195, 255),
    ),
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def encode_png_rgba(width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> bytes:
    """Minimal clean-room RGBA PNG encoder using stdlib struct + zlib."""

    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type: None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=9)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")


def render_shiny_bucket_png(
    primary: tuple[int, int, int, int],
    accent: tuple[int, int, int, int],
) -> bytes:
    """Synthesize a clean-room 16x16 golden-rimmed shiny mob bucket texture."""
    w, h = 16, 16
    empty = (0, 0, 0, 0)
    pixels = [empty] * (w * h)

    def put(x: int, y: int, rgba: tuple[int, int, int, int]) -> None:
        if 0 <= x < w and 0 <= y < h:
            pixels[y * w + x] = rgba

    # Golden gleaming bucket palette (clean-room).
    gold_dark = (158, 112, 22, 255)
    gold_mid = (224, 178, 52, 255)
    gold_bright = (255, 228, 118, 255)
    gold_shine = (255, 250, 210, 255)
    water_deep = (52, 132, 218, 255)
    water_mid = (96, 184, 248, 255)
    sparkle_a = (255, 255, 240, 255)
    sparkle_b = (160, 245, 255, 255)
    eye = (28, 24, 34, 255)

    # Outer bucket rim (rows 6..7) and body (rows 8..13)
    for x in range(3, 13):
        put(x, 6, gold_dark if x in (3, 12) else gold_bright)
        put(x, 7, gold_dark if x in (3, 12) else gold_mid)
    for y in range(8, 13):
        left = 3 if y < 11 else 4
        right = 12 if y < 11 else 11
        for x in range(left, right + 1):
            if x == left or x == right:
                put(x, y, gold_dark)
            elif x == left + 1:
                put(x, y, gold_bright)
            elif x == right - 1:
                put(x, y, gold_dark)
            else:
                put(x, y, gold_mid)
    for x in range(5, 11):
        put(x, 13, gold_dark)
    # Specular stripe on bucket
    put(5, 9, gold_shine)
    put(5, 10, gold_shine)

    # Water oval inside top rim
    for x in range(4, 12):
        put(x, 7, water_deep if x in (4, 11) else water_mid)
    for x in range(5, 11):
        put(x, 6, water_deep)

    # Stylized fish / axolotl silhouette peeking out of the shiny water
    for x in range(6, 10):
        put(x, 4, primary)
        put(x, 5, primary)
    put(5, 5, accent)
    put(10, 4, accent)
    put(10, 5, accent)
    put(7, 3, primary)
    put(8, 3, accent)
    put(7, 4, eye)
    put(9, 4, eye)

    # Floating shiny sparkles (4-point star dots)
    put(2, 3, sparkle_a)
    put(1, 3, sparkle_b)
    put(3, 3, sparkle_b)
    put(2, 2, sparkle_b)
    put(2, 4, sparkle_b)

    put(13, 2, sparkle_a)
    put(12, 2, sparkle_b)
    put(14, 2, sparkle_b)
    put(13, 1, sparkle_b)

    put(13, 11, sparkle_a)
    put(14, 11, sparkle_b)

    return encode_png_rgba(w, h, pixels)


def build_data() -> dict[str, int]:
    # Numeric data map matching Shiny!'s SpawnChanceMap (ender dragon 5%).
    write_json(
        MOD_DIR / "data" / "shiny" / "data_maps" / "entity_type" / "spawn_chance_map.json",
        {
            "values": {
                "minecraft:ender_dragon": {
                    "spawnChance": 0.05,
                }
            }
        },
    )

    # 5 Horizon 26.4.1 item declarations copying vanilla mob bucket templates.
    for item_id, template, _name, _p, _a in SHINY_BUCKETS:
        write_json(
            MOD_DIR / "data" / "shiny" / "horizon" / "item" / f"{item_id}.json",
            {
                "template": template,
            },
        )

    return {"data_maps": 1, "items": len(SHINY_BUCKETS)}


def build_cleanroom_assets() -> dict[str, int]:
    lang: dict[str, str] = {}
    for item_id, _template, display_name, primary, accent in SHINY_BUCKETS:
        # Procedural 16x16 texture
        tex_path = MOD_DIR / "assets" / "shiny" / "textures" / "item" / f"{item_id}.png"
        tex_path.parent.mkdir(parents=True, exist_ok=True)
        tex_path.write_bytes(render_shiny_bucket_png(primary, accent))

        # Horizon 26.4.1 item definition
        write_json(
            MOD_DIR / "assets" / "shiny" / "items" / f"{item_id}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"shiny:item/{item_id}",
                }
            },
        )

        # Standard item/generated model referencing our clean-room texture
        write_json(
            MOD_DIR / "assets" / "shiny" / "models" / "item" / f"{item_id}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {
                    "layer0": f"shiny:item/{item_id}",
                },
            },
        )

        lang[f"item.shiny.{item_id}"] = display_name

    # Clean-room English localization for our 5 bucket items and dragon display key.
    lang["entity.shiny.shiny_ender_dragon"] = "Shiny Ender Dragon"
    write_json(MOD_DIR / "assets" / "shiny" / "lang" / "en_us.json", lang)

    return {"textures": len(SHINY_BUCKETS), "models": len(SHINY_BUCKETS), "lang_keys": len(lang)}


def main() -> None:
    data_counts = build_data()
    asset_counts = build_cleanroom_assets()
    print(f"[ARR_CLEANROOM] data={data_counts} assets={asset_counts} (0 upstream ARR files copied)")


if __name__ == "__main__":
    main()
