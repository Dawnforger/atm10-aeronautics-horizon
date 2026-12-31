#!/usr/bin/env python3
"""Generate 100% clean-room original mod/assets and mod/data for Shiny! on Horizon 26.4.1.

Asset policy: CLEAN_ROOM_ORIGINAL
Standalone .hmod with zero [[jar]] dependencies. Uses scaffold/cleanroom_art.py
helpers to synthesize crisp 16x16 shimmering metallic/crystal shiny mob buckets.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as art

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# 5 shiny bucket items matching ModItems in Shiny! (clean-room definitions).
# Tuple: (item_id, template_item, display_name, mob_primary_rgb, mob_accent_rgb, sparkle_rgb)
SHINY_BUCKETS = [
    (
        "shiny_pufferfish_bucket",
        "minecraft:pufferfish_bucket",
        "Bucket of Shiny Pufferfish",
        (255, 224, 96),
        (255, 148, 42),
        (255, 250, 178),
    ),
    (
        "shiny_salmon_bucket",
        "minecraft:salmon_bucket",
        "Bucket of Shiny Salmon",
        (255, 204, 108),
        (88, 228, 212),
        (182, 255, 246),
    ),
    (
        "shiny_cod_bucket",
        "minecraft:cod_bucket",
        "Bucket of Shiny Cod",
        (246, 224, 148),
        (194, 146, 68),
        (255, 248, 198),
    ),
    (
        "shiny_tropical_fish_bucket",
        "minecraft:tropical_fish_bucket",
        "Bucket of Shiny Tropical Fish",
        (255, 118, 218),
        (255, 236, 108),
        (255, 196, 248),
    ),
    (
        "shiny_axolotl_bucket",
        "minecraft:axolotl_bucket",
        "Bucket of Shiny Axolotl",
        (255, 238, 148),
        (255, 122, 196),
        (214, 248, 255),
    ),
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def render_shiny_bucket(
    item_id: str,
    primary: tuple[int, int, int],
    accent: tuple[int, int, int],
    sparkle: tuple[int, int, int],
) -> Image.Image:
    """Synthesize a crisp 16x16 clean-room shimmering metallic/crystal mob bucket."""
    # Seed deterministically through cleanroom_art so palette sheen shifts subtly per item.
    seed = art._hash_bytes(f"cleanroom:shiny:{item_id}:i")
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()

    metal_hi = (255, 246, 196, 255)
    metal_mid = (232, 190, 68, 255)
    metal_shd = (164, 118, 28, 255)
    metal_out = (86, 58, 18, 255)
    sheen_prism = (184, 246, 255, 255)
    water_hi = (122, 208, 255, 255)
    water_mid = (58, 148, 232, 255)
    water_deep = (34, 92, 176, 255)
    eye = (26, 22, 34, 255)

    p_hi = art._tint(primary, 1.24, 16)
    p_mid = art._tint(primary, 1.0)
    p_shd = art._tint(primary, 0.72)
    a_mid = art._tint(accent, 1.05)
    sp_hi = (255, 255, 248, 255)
    sp_mid = art._tint(sparkle, 1.0)

    def put(x: int, y: int, rgba: tuple[int, int, int, int]) -> None:
        if 0 <= x < 16 and 0 <= y < 16:
            px[x, y] = rgba

    # Shimmering gold/crystal bucket rim & tapered body
    for x in range(3, 13):
        put(x, 6, metal_out if x in (3, 12) else metal_hi)
        put(x, 7, metal_out if x in (3, 12) else metal_mid)
    for y in range(8, 13):
        left = 3 if y < 11 else 4
        right = 12 if y < 11 else 11
        for x in range(left, right + 1):
            if x in (left, right):
                put(x, y, metal_out)
            elif x == left + 1:
                put(x, y, metal_hi if y % 2 == 0 else sheen_prism)
            elif x == left + 2:
                put(x, y, metal_mid)
            elif x == right - 1:
                put(x, y, metal_shd)
            else:
                n = art._noise(seed, x, y)
                put(x, y, metal_hi if n > 0.76 else metal_mid if n > 0.28 else metal_shd)
    for x in range(5, 11):
        put(x, 13, metal_out)
    # Specular metallic glint band
    put(5, 8, sp_hi)
    put(5, 9, metal_hi)
    put(6, 10, sheen_prism)
    put(6, 11, metal_hi)

    # Shimmering crystal water surface inside rim
    for x in range(4, 12):
        put(x, 7, water_deep if x in (4, 11) else (water_hi if x in (5, 7) else water_mid))
    for x in range(5, 11):
        put(x, 6, water_deep if x in (5, 10) else water_mid)

    # Distinct mob silhouette peeking from water
    if "pufferfish" in item_id:
        for y in range(3, 6):
            for x in range(6, 10):
                put(x, y, p_hi if y == 3 else p_mid)
        put(5, 3, a_mid); put(5, 5, a_mid); put(10, 3, a_mid); put(10, 5, a_mid)
        put(7, 2, a_mid); put(8, 2, a_mid)
        put(7, 4, eye); put(9, 4, eye)
    elif "axolotl" in item_id:
        for x in range(6, 10):
            put(x, 4, p_mid); put(x, 5, p_shd)
        put(6, 3, p_hi); put(7, 3, p_hi); put(8, 3, p_hi); put(9, 3, p_mid)
        # Signature feathery gills
        put(5, 3, a_mid); put(5, 4, a_mid); put(4, 3, a_mid)
        put(10, 3, a_mid); put(10, 4, a_mid); put(11, 3, a_mid)
        put(7, 4, eye); put(9, 4, eye)
    else:
        for x in range(6, 10):
            put(x, 4, p_mid); put(x, 5, p_shd)
        put(7, 3, p_hi); put(8, 3, a_mid)
        put(5, 4, a_mid); put(5, 5, a_mid)
        put(10, 4, a_mid); put(10, 5, p_shd)
        put(7, 4, eye); put(9, 4, eye)

    # Four-point crystal sparkles
    for sx, sy in ((2, 3), (13, 2), (13, 11)):
        put(sx, sy, sp_hi)
        for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            put(sx + dx, sy + dy, sp_mid if (sx, sy) != (13, 11) else sheen_prism)

    return img


def build_data() -> dict[str, int]:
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
    for item_id, template, _name, _p, _a, _s in SHINY_BUCKETS:
        write_json(
            MOD_DIR / "data" / "shiny" / "horizon" / "item" / f"{item_id}.json",
            {"template": template},
        )
    return {"data_maps": 1, "items": len(SHINY_BUCKETS)}


def build_cleanroom_assets() -> dict[str, int]:
    lang: dict[str, str] = {}
    for item_id, _template, display_name, primary, accent, sparkle in SHINY_BUCKETS:
        img = render_shiny_bucket(item_id, primary, accent, sparkle)
        art.save_png(img, MOD_DIR / "assets" / "shiny" / "textures" / "item" / f"{item_id}.png")
        write_json(
            MOD_DIR / "assets" / "shiny" / "items" / f"{item_id}.json",
            {"model": {"type": "minecraft:model", "model": f"shiny:item/{item_id}"}},
        )
        write_json(
            MOD_DIR / "assets" / "shiny" / "models" / "item" / f"{item_id}.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"shiny:item/{item_id}"}},
        )
        lang[f"item.shiny.{item_id}"] = display_name

    lang["entity.shiny.shiny_ender_dragon"] = "Shiny Ender Dragon"
    lang["itemGroup.shiny"] = "Shiny!"
    lang["itemGroup.shiny.shiny"] = "Shiny!"
    write_json(MOD_DIR / "assets" / "shiny" / "lang" / "en_us.json", lang)
    return {"textures": len(SHINY_BUCKETS), "models": len(SHINY_BUCKETS), "lang_keys": len(lang)}


def main() -> None:
    data_counts = build_data()
    asset_counts = build_cleanroom_assets()
    print(f"[CLEAN_ROOM_ORIGINAL] data={data_counts} assets={asset_counts} (0 [[jar]], 0 upstream ARR files)")


if __name__ == "__main__":
    main()
