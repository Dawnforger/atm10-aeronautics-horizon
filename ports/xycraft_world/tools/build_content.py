#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and model overrides for XyCraft World (`xycraft_world`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Client textures/lang/vanilla-valid models layer passively via `[[jar]]` taking `["assets/xycraft_world"]`.
- Emits 100% clean-room procedural 16x16 RGBA cloud/matte/gem PNGs, clean-room vanilla element
  block/item models (replacing all `xycraft_core:block/cloudfx`, `xycraft_core:connected_textures`,
  `neoforge:obj`, and `neoforge:composite` custom loaders), clean-room blockstate overrides,
  all 326 MC 26.4.1 `assets/xycraft_world/items/*.json` definitions, and
  `assets/minecraft/atlases/blocks.json`.
- Only owns `xycraft_world` (+ `minecraft`/`c` tags + `minecraft/atlases/blocks.json`). Never emits
  foreign compat namespaces (`ae2`, `create`, `mekanism`, `neoforge`, `xycraft`).
"""
from __future__ import annotations

import json
import math
import shutil
import struct
import sys
import zipfile
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/xycraft_world-0.7.53.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"
NS = "xycraft_world"

XY_COLORS = ["blue", "dark", "green", "light", "red"]
DYE_COLORS = [
    "black", "blue", "brown", "cyan", "gray", "green", "light_blue", "light_gray",
    "lime", "magenta", "orange", "pink", "purple", "red", "white", "yellow",
]

# Clean-room Xychorium glow palette (low, high) RGB tuples.
XY_CLOUD_PALETTE: dict[str, tuple[tuple[int, int, int], tuple[int, int, int]]] = {
    "blue": ((0x0C, 0x3E, 0xC8), (0x3D, 0x98, 0xFF)),
    "dark": ((0x14, 0x14, 0x18), (0x38, 0x3A, 0x48)),
    "green": ((0x00, 0xB8, 0x24), (0x54, 0xFF, 0x5E)),
    "light": ((0xD4, 0xDE, 0xEC), (0xFF, 0xFF, 0xFF)),
    "red": ((0xC0, 0x0C, 0x18), (0xFF, 0x4A, 0x3D)),
}

# Standard Minecraft dye RGB colors matching rules.rs.
DYE_HEX: dict[str, int] = {
    "black": 0x1D1D21,
    "blue": 0x3C44AA,
    "brown": 0x835432,
    "cyan": 0x169C9C,
    "gray": 0x474F52,
    "green": 0x5E7C16,
    "light_blue": 0x3AB3DA,
    "light_gray": 0x9D9D97,
    "lime": 0x80C71F,
    "magenta": 0xC74EBD,
    "orange": 0xF9801D,
    "pink": 0xF38BAA,
    "purple": 0x8932B8,
    "red": 0xB02E26,
    "white": 0xF9FFFE,
    "yellow": 0xFED83D,
}

# Slight inset prevents Z-fighting between inner cloud layer and outer cutout overlay.
CLOUD_MIN = 0.02
CLOUD_MAX = 15.98


def _dye_palette(hex_rgb: int) -> tuple[tuple[int, int, int], tuple[int, int, int]]:
    r = (hex_rgb >> 16) & 0xFF
    g = (hex_rgb >> 8) & 0xFF
    b = hex_rgb & 0xFF
    low = (int(r * 0.62), int(g * 0.62), int(b * 0.62))
    high = (min(255, int(r * 1.18 + 18)), min(255, int(g * 1.18 + 18)), min(255, int(b * 1.18 + 18)))
    return low, high


def _png_chunk(tag: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)


def _write_png(out_path: Path, size: int, rows: bytes) -> None:
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(rows, level=9)
    png = b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", idat) + _png_chunk(b"IEND", b"")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(png)


def write_cloud_png(
    out_path: Path,
    low: tuple[int, int, int],
    high: tuple[int, int, int],
    *,
    alpha: int = 255,
    phase: float = 0.0,
) -> None:
    """Write a clean-room 16x16 seamless crystalline-cloud RGBA PNG."""
    size = 16
    raw = bytearray()
    for y in range(size):
        raw.append(0)
        v = (y / size) * 2.0 * math.pi
        for x in range(size):
            u = (x / size) * 2.0 * math.pi
            w1 = math.sin(u + v + phase) * 0.45
            w2 = math.cos(2.0 * u - v - phase * 0.5) * 0.35
            w3 = math.sin(u - 2.0 * v + 0.7) * 0.20
            t = max(0.0, min(1.0, 0.5 + 0.48 * (w1 + w2 + w3)))
            r = int(round(low[0] + (high[0] - low[0]) * t))
            g = int(round(low[1] + (high[1] - low[1]) * t))
            b = int(round(low[2] + (high[2] - low[2]) * t))
            raw.extend((r, g, b, alpha))
    _write_png(out_path, size, bytes(raw))


def write_matte_dye_png(out_path: Path, hex_rgb: int) -> None:
    """Write a clean-room 16x16 subtle framed matte block RGBA PNG matching dye color."""
    size = 16
    br = (hex_rgb >> 16) & 0xFF
    bg = (hex_rgb >> 8) & 0xFF
    bb = hex_rgb & 0xFF
    raw = bytearray()
    for y in range(size):
        raw.append(0)
        for x in range(size):
            edge = x == 0 or y == 0 or x == size - 1 or y == size - 1
            inner_bevel = x == 1 or y == 1 or x == size - 2 or y == size - 2
            if edge:
                shade = 0.76
            elif inner_bevel:
                shade = 1.09 if (x == 1 or y == 1) else 0.88
            else:
                checker = ((x + y) & 1) * 0.03
                shade = 0.96 + checker
            r = max(0, min(255, int(round(br * shade))))
            g = max(0, min(255, int(round(bg * shade))))
            b = max(0, min(255, int(round(bb * shade))))
            raw.extend((r, g, b, 255))
    _write_png(out_path, size, bytes(raw))


def write_gem_icon_png(out_path: Path) -> None:
    """Write a clean-room 16x16 diamond crystal icon RGBA PNG for standalone `xychorium_gem`."""
    size = 16
    raw = bytearray()
    for y in range(size):
        raw.append(0)
        dy = abs(y - 7.5)
        for x in range(size):
            dx = abs(x - 7.5)
            d = dx * 1.15 + dy * 0.95
            if d > 6.8:
                raw.extend((0, 0, 0, 0))
            elif d > 5.7:
                raw.extend((0x1A, 0x3F, 0x8A, 255))
            else:
                t = max(0.0, min(1.0, 1.0 - (d / 5.8)))
                highlight = 0.35 if (x < 7 and y < 7) else 0.0
                r = min(255, int(round(45 + 155 * (t + highlight))))
                g = min(255, int(round(115 + 130 * (t + highlight))))
                b = min(255, int(round(215 + 40 * (t + highlight))))
                raw.extend((r, g, b, 255))
    _write_png(out_path, size, bytes(raw))


def wj(rel: str, obj: object) -> None:
    cc.write_json(DATA_DIR / rel, obj)


def wa(rel: str, obj: object) -> None:
    cc.write_json(ASSETS_DIR / rel, obj)


# ---------------------------------------------------------------------------
# Loot tables (exact 313 upstream block loot tables in Horizon 26.4.1 schema)
# ---------------------------------------------------------------------------

def loot_self(block_path: str, item_path: str | None = None) -> dict:
    drop = f"{NS}:{item_path or block_path}"
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": drop}],
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_path}",
    }


def loot_ore(block_path: str, drop_item: str, *, min_count: int = 1, max_count: int = 1) -> dict:
    modifiers = []
    if max_count > 1:
        modifiers.append(
            {
                "type": "minecraft:set_count",
                "add": False,
                "count": {"type": "minecraft:uniform", "min": float(min_count), "max": float(max_count)},
            }
        )
    modifiers.extend(
        [
            {
                "type": "minecraft:apply_bonus",
                "enchantment": "minecraft:fortune",
                "formula": "minecraft:ore_drops",
            },
            {"type": "minecraft:explosion_decay"},
        ]
    )
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [
                    {
                        "type": "minecraft:alternatives",
                        "children": [
                            {
                                "type": "minecraft:item",
                                "condition": "minecraft:tool/can_silk_touch",
                                "name": f"{NS}:{block_path}",
                            },
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{drop_item}",
                                "modifier": modifiers,
                            },
                        ],
                    }
                ],
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_path}",
    }


def loot_empty(block_path: str) -> dict:
    return {"type": "minecraft:block", "random_sequence": f"{NS}:blocks/{block_path}"}


def generate_loot_tables() -> int:
    count = 0

    def add(path: str, table: dict) -> None:
        nonlocal count
        wj(f"{NS}/loot_table/blocks/{path}.json", table)
        count += 1

    # Geyser drops nothing
    add("geyser", loot_empty("geyser"))

    # Aluminum ores -> raw_aluminum
    for p in ["aluminum_ore_stone", "aluminum_ore_deepslate", "aluminum_ore_kivi"]:
        add(p, loot_ore(p, "raw_aluminum"))

    # Xychorium ores -> xychorium_gem_<color> (1..=3)
    for c in XY_COLORS:
        for prefix in ["xychorium_ore_stone", "xychorium_ore_deepslate", "xychorium_ore_kivi"]:
            p = f"{prefix}_{c}"
            add(p, loot_ore(p, f"xychorium_gem_{c}", min_count=1, max_count=3))

    # Self-dropping blocks (102)
    self_blocks = [
        "aluminum_bricks", "aluminum_tiles", "aluminum_storage", "raw_aluminum_block",
        "aluminum_torch", "copper_torch",
        "kivi", "kivi_rajan", "smooth_kivi", "kivi_bricks", "kivi_tiles",
        "glass_viewer", "glass_viewer_dark", "glass_viewer_dire", "glass_viewer_glowing",
        "glass_viewer_glowing_clear", "glass_viewer_immortal", "glass_viewer_phantom",
        "glass_viewer_phantom_dark", "glass_viewer_phantom_glowing",
        "glass_viewer_reinforced", "glass_viewer_silicon",
    ]
    for c in XY_COLORS:
        self_blocks.extend(
            [
                f"aluminum_bricks_cloud_{c}", f"aluminum_tiles_cloud_{c}",
                f"aluminum_pillar_{c}", f"aluminum_trim_{c}",
                f"kivi_bricks_cloud_{c}", f"kivi_tiles_cloud_{c}",
                f"kivi_pillar_{c}", f"kivi_trim_{c}",
                f"immortal_aluminum_{c}", f"immortal_stone_{c}",
                f"xychorium_storage_{c}",
                f"inverted_bricks_cloud_{c}", f"inverted_tiles_cloud_{c}",
                f"matte_xychorium_bricks_{c}", f"matte_xychorium_bricks_shiny_{c}",
                f"matte_xychorium_layers_shiny_{c}",
            ]
        )
    for p in sorted(self_blocks):
        add(p, loot_self(p))

    # Dyeable families match upstream loot tables (drop default pink/white item).
    for d in DYE_COLORS:
        add(f"aurey_block_fx_{d}", loot_self(f"aurey_block_fx_{d}", "aurey_block_matte_pink"))
        add(f"aurey_block_matte_{d}", loot_self(f"aurey_block_matte_{d}", "aurey_block_matte_pink"))
        add(f"aurey_block_fx_glowing_{d}", loot_self(f"aurey_block_fx_glowing_{d}", "aurey_block_matte_glowing_pink"))
        add(f"aurey_block_matte_glowing_{d}", loot_self(f"aurey_block_matte_glowing_{d}", "aurey_block_matte_glowing_pink"))

        add(f"glass_viewer_rgb_{d}", loot_self(f"glass_viewer_rgb_{d}", "glass_viewer_rgb_white"))
        add(f"glass_viewer_rgb_glowing_{d}", loot_self(f"glass_viewer_rgb_glowing_{d}", "glass_viewer_rgb_glowing_white"))

        add(f"lamp_cube_{d}", loot_self(f"lamp_cube_{d}", "lamp_cube_white"))
        add(f"lamp_flush_{d}", loot_self(f"lamp_flush_{d}", "lamp_flush_white"))
        add(f"lamp_lantern_{d}", loot_self(f"lamp_lantern_{d}", "lamp_lantern_white"))
        add(f"lamp_pillar_{d}", loot_self(f"lamp_pillar_{d}", "lamp_pillar_white"))

        add(f"lamp_rgb_glowing_{d}", loot_self(f"lamp_rgb_glowing_{d}", "lamp_rgb_glowing_white"))
        add(f"lamp_rgb_glowing_inverted_{d}", loot_self(f"lamp_rgb_glowing_inverted_{d}", "lamp_rgb_glowing_inverted_white"))

    assert count == 313, f"expected 313 block loot tables, got {count}"
    return count


# ---------------------------------------------------------------------------
# Worldgen (7 configured features + 7 placed features = 14)
# ---------------------------------------------------------------------------

def ore_configured(size: int, targets: list[tuple[str, str]]) -> dict:
    return {
        "type": "minecraft:ore",
        "discard_chance_on_air_exposure": 0.0,
        "size": size,
        "targets": [
            {"state": state, "target": {"predicate_type": "minecraft:tag_match", "tag": tag}}
            for state, tag in targets
        ],
    }


def generate_worldgen() -> int:
    wj(f"{NS}/worldgen/feature/ore_kivi.json", ore_configured(64, [(f"{NS}:kivi", "minecraft:base_stone_overworld")]))
    wj(
        f"{NS}/worldgen/placed_feature/ore_kivi.json",
        {
            "feature": f"{NS}:ore_kivi",
            "placement": [
                {"type": "minecraft:rarity_filter", "chance": 2},
                {"type": "minecraft:in_square"},
                {
                    "type": "minecraft:height_range",
                    "height": {
                        "type": "minecraft:uniform",
                        "min_inclusive": {"absolute": 0},
                        "max_inclusive": {"absolute": 60},
                    },
                },
                {"type": "minecraft:biome"},
            ],
        },
    )
    wj(
        f"{NS}/worldgen/feature/ore_aluminum.json",
        ore_configured(
            28,
            [
                (f"{NS}:aluminum_ore_stone", "minecraft:stone_ore_replaceables"),
                (f"{NS}:aluminum_ore_deepslate", "minecraft:deepslate_ore_replaceables"),
                (f"{NS}:aluminum_ore_kivi", f"{NS}:kivi_ore_replaceables"),
            ],
        ),
    )
    wj(
        f"{NS}/worldgen/placed_feature/ore_aluminum.json",
        {
            "feature": f"{NS}:ore_aluminum",
            "placement": [
                {"type": "minecraft:rarity_filter", "chance": 2},
                {"type": "minecraft:in_square"},
                {
                    "type": "minecraft:height_range",
                    "height": {
                        "type": "minecraft:uniform",
                        "min_inclusive": {"above_bottom": 30},
                        "max_inclusive": {"above_bottom": 120},
                    },
                },
                {"type": "minecraft:biome"},
            ],
        },
    )
    for c in XY_COLORS:
        wj(
            f"{NS}/worldgen/feature/ore_xy_{c}.json",
            ore_configured(
                8,
                [
                    (f"{NS}:xychorium_ore_stone_{c}", "minecraft:stone_ore_replaceables"),
                    (f"{NS}:xychorium_ore_deepslate_{c}", "minecraft:deepslate_ore_replaceables"),
                    (f"{NS}:xychorium_ore_kivi_{c}", f"{NS}:kivi_ore_replaceables"),
                ],
            ),
        )
        wj(
            f"{NS}/worldgen/placed_feature/ore_xy_{c}.json",
            {
                "feature": f"{NS}:ore_xy_{c}",
                "placement": [
                    {"type": "minecraft:count", "count": 2},
                    {"type": "minecraft:in_square"},
                    {
                        "type": "minecraft:height_range",
                        "height": {
                            "type": "minecraft:trapezoid",
                            "min_inclusive": {"above_bottom": 40},
                            "max_inclusive": {"above_bottom": 120},
                        },
                    },
                    {"type": "minecraft:biome"},
                ],
            },
        )
    return 14


# ---------------------------------------------------------------------------
# Tags (`xycraft_world`, `minecraft`, `c` — zero foreign namespaces)
# ---------------------------------------------------------------------------

def generate_tags() -> int:
    count = 0

    def tag(rel: str, values: list[str]) -> None:
        nonlocal count
        wj(rel, {"replace": False, "values": sorted(set(values))})
        count += 1

    tag(f"{NS}/tags/block/kivi_ore_replaceables.json", [f"{NS}:kivi"])
    for c in XY_COLORS:
        tag(
            f"{NS}/tags/item/colors/{c}.json",
            [
                f"{NS}:xychorium_gem_{c}",
                f"{NS}:xychorium_storage_{c}",
                f"{NS}:aluminum_bricks_cloud_{c}",
                f"{NS}:aluminum_tiles_cloud_{c}",
                f"{NS}:aluminum_pillar_{c}",
                f"{NS}:aluminum_trim_{c}",
                f"{NS}:kivi_bricks_cloud_{c}",
                f"{NS}:kivi_tiles_cloud_{c}",
                f"{NS}:kivi_pillar_{c}",
                f"{NS}:kivi_trim_{c}",
                f"{NS}:inverted_bricks_cloud_{c}",
                f"{NS}:inverted_tiles_cloud_{c}",
            ],
        )

    aluminum_ores = [f"{NS}:aluminum_ore_stone", f"{NS}:aluminum_ore_deepslate", f"{NS}:aluminum_ore_kivi"]
    xy_ores = [
        f"{NS}:xychorium_ore_{g}_{c}"
        for g in ("stone", "deepslate", "kivi")
        for c in XY_COLORS
    ]
    immortal_blocks = [f"{NS}:glass_viewer_immortal"] + [
        f"{NS}:immortal_{m}_{c}" for m in ("aluminum", "stone") for c in XY_COLORS
    ]
    kivi_blocks = [
        f"{NS}:kivi", f"{NS}:kivi_rajan", f"{NS}:smooth_kivi", f"{NS}:kivi_bricks", f"{NS}:kivi_tiles"
    ] + [
        f"{NS}:kivi_{k}_{c}"
        for k in ("bricks_cloud", "tiles_cloud", "pillar", "trim")
        for c in XY_COLORS
    ]
    alum_blocks = [
        f"{NS}:aluminum_bricks", f"{NS}:aluminum_tiles", f"{NS}:aluminum_storage", f"{NS}:raw_aluminum_block"
    ] + [
        f"{NS}:aluminum_{k}_{c}"
        for k in ("bricks_cloud", "tiles_cloud", "pillar", "trim")
        for c in XY_COLORS
    ]
    glass_blocks = [
        f"{NS}:glass_viewer", f"{NS}:glass_viewer_dark", f"{NS}:glass_viewer_dire",
        f"{NS}:glass_viewer_glowing", f"{NS}:glass_viewer_glowing_clear",
        f"{NS}:glass_viewer_immortal", f"{NS}:glass_viewer_phantom",
        f"{NS}:glass_viewer_phantom_dark", f"{NS}:glass_viewer_phantom_glowing",
        f"{NS}:glass_viewer_reinforced", f"{NS}:glass_viewer_silicon",
    ] + [f"{NS}:glass_viewer_rgb_{d}" for d in DYE_COLORS] + [
        f"{NS}:glass_viewer_rgb_glowing_{d}" for d in DYE_COLORS
    ]
    lamps = [
        f"{NS}:lamp_{kind}_{d}"
        for kind in ("cube", "flush", "lantern", "pillar", "rgb_glowing", "rgb_glowing_inverted")
        for d in DYE_COLORS
    ] + [f"{NS}:lamp_pole"]

    tag("minecraft/tags/block/mineable/pickaxe.json", aluminum_ores + xy_ores + kivi_blocks + alum_blocks + immortal_blocks + [f"{NS}:geyser"] + [f"{NS}:xychorium_storage_{c}" for c in XY_COLORS])
    tag("minecraft/tags/block/needs_stone_tool.json", aluminum_ores + xy_ores + [f"{NS}:aluminum_storage", f"{NS}:raw_aluminum_block"])
    tag("minecraft/tags/block/impermeable.json", glass_blocks)
    tag("minecraft/tags/block/dragon_immune.json", immortal_blocks + [f"{NS}:geyser"])
    tag("minecraft/tags/block/wither_immune.json", immortal_blocks + [f"{NS}:geyser"])
    tag("minecraft/tags/block/beacon_base_blocks.json", [f"{NS}:aluminum_storage"] + [f"{NS}:xychorium_storage_{c}" for c in XY_COLORS])
    tag("minecraft/tags/block/dampens_vibrations.json", [f"{NS}:glass_viewer_dark", f"{NS}:glass_viewer_phantom_dark"])
    tag("minecraft/tags/block/occludes_vibration_signals.json", [f"{NS}:glass_viewer_dark", f"{NS}:glass_viewer_phantom_dark"])
    tag("minecraft/tags/block/wall_post_override.json", [f"{NS}:aluminum_torch", f"{NS}:copper_torch"])
    tag("minecraft/tags/item/stone_bricks.json", [f"{NS}:kivi_bricks"])

    tag("c/tags/block/ores.json", aluminum_ores + xy_ores)
    tag("c/tags/block/ores/aluminum.json", aluminum_ores)
    tag("c/tags/block/ores/xychorium.json", xy_ores)
    tag("c/tags/block/storage_blocks.json", [f"{NS}:aluminum_storage", f"{NS}:raw_aluminum_block"] + [f"{NS}:xychorium_storage_{c}" for c in XY_COLORS])
    tag("c/tags/block/stones.json", [f"{NS}:kivi", f"{NS}:kivi_rajan", f"{NS}:smooth_kivi"])
    tag("c/tags/block/glass_blocks.json", glass_blocks)

    tag("c/tags/item/ingots.json", [f"{NS}:aluminum_ingot"])
    tag("c/tags/item/ingots/aluminum.json", [f"{NS}:aluminum_ingot"])
    tag("c/tags/item/nuggets.json", [f"{NS}:aluminum_nugget"])
    tag("c/tags/item/nuggets/aluminum.json", [f"{NS}:aluminum_nugget"])
    tag("c/tags/item/raw_materials.json", [f"{NS}:raw_aluminum"])
    tag("c/tags/item/raw_materials/aluminum.json", [f"{NS}:raw_aluminum"])
    tag("c/tags/item/gems.json", [f"{NS}:xychorium_gem_{c}" for c in XY_COLORS])
    tag("c/tags/item/gems/xychorium.json", [f"{NS}:xychorium_gem_{c}" for c in XY_COLORS])
    tag("c/tags/item/ores.json", aluminum_ores + xy_ores)
    tag("c/tags/item/ores/aluminum.json", aluminum_ores)
    tag("c/tags/item/ores/xychorium.json", xy_ores)
    tag("c/tags/item/storage_blocks.json", [f"{NS}:aluminum_storage", f"{NS}:raw_aluminum_block"] + [f"{NS}:xychorium_storage_{c}" for c in XY_COLORS])
    tag("c/tags/item/storage_blocks/aluminum.json", [f"{NS}:aluminum_storage"])
    tag("c/tags/item/storage_blocks/raw_aluminum.json", [f"{NS}:raw_aluminum_block"])
    tag("c/tags/item/glass_blocks.json", glass_blocks)
    tag("c/tags/item/light_emitters.json", lamps)
    tag("c/tags/item/stones.json", [f"{NS}:kivi", f"{NS}:kivi_rajan", f"{NS}:smooth_kivi"])
    return count


# ---------------------------------------------------------------------------
# Clean-room MC 26.4.1 recipes (flat string ingredients, zero neoforge:*)
# ---------------------------------------------------------------------------

def generate_recipes() -> int:
    count = 0

    def rec(name: str, obj: dict) -> None:
        nonlocal count
        wj(f"{NS}/recipe/{name}.json", obj)
        count += 1

    # Smelting & blasting raw aluminum -> aluminum ingot
    rec(
        "smelting_aluminum_ingot",
        {
            "type": "minecraft:smelting",
            "category": "misc",
            "cookingtime": 200,
            "experience": 0.7,
            "ingredient": "#c:raw_materials/aluminum",
            "result": {"id": f"{NS}:aluminum_ingot", "count": 1},
        },
    )
    rec(
        "blasting_aluminum_ingot",
        {
            "type": "minecraft:blasting",
            "category": "misc",
            "cookingtime": 100,
            "experience": 0.7,
            "ingredient": "#c:raw_materials/aluminum",
            "result": {"id": f"{NS}:aluminum_ingot", "count": 1},
        },
    )
    # Packing / unpacking aluminum
    rec("aluminum_ingot_from_nuggets", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["NNN", "NNN", "NNN"], "key": {"N": "#c:nuggets/aluminum"}, "result": {"id": f"{NS}:aluminum_ingot", "count": 1}})
    rec("aluminum_nuggets_from_ingot", {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ["#c:ingots/aluminum"], "result": {"id": f"{NS}:aluminum_nugget", "count": 9}})
    rec("aluminum_storage_from_ingots", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["III", "III", "III"], "key": {"I": "#c:ingots/aluminum"}, "result": {"id": f"{NS}:aluminum_storage", "count": 1}})
    rec("aluminum_ingots_from_storage", {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [f"{NS}:aluminum_storage"], "result": {"id": f"{NS}:aluminum_ingot", "count": 9}})
    rec("raw_aluminum_block_from_raw", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["RRR", "RRR", "RRR"], "key": {"R": "#c:raw_materials/aluminum"}, "result": {"id": f"{NS}:raw_aluminum_block", "count": 1}})
    rec("raw_aluminum_from_block", {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [f"{NS}:raw_aluminum_block"], "result": {"id": f"{NS}:raw_aluminum", "count": 9}})

    # Base aluminum & kivi bricks/tiles (matching upstream shapes)
    rec("aluminum_bricks", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["II", "II"], "key": {"I": "#c:ingots/aluminum"}, "result": {"id": f"{NS}:aluminum_bricks", "count": 4}})
    rec("aluminum_tiles", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["BB", "BB"], "key": {"B": f"{NS}:aluminum_bricks"}, "result": {"id": f"{NS}:aluminum_tiles", "count": 4}})
    rec("kivi_bricks", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["KK", "KK"], "key": {"K": f"{NS}:kivi"}, "result": {"id": f"{NS}:kivi_bricks", "count": 4}})
    rec("kivi_tiles", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["BB", "BB"], "key": {"B": f"{NS}:kivi_bricks"}, "result": {"id": f"{NS}:kivi_tiles", "count": 4}})
    rec("smelting_smooth_kivi", {"type": "minecraft:smelting", "category": "blocks", "cookingtime": 200, "experience": 0.1, "ingredient": f"{NS}:kivi", "result": {"id": f"{NS}:smooth_kivi", "count": 1}})

    for out in ["kivi_rajan", "kivi_bricks", "kivi_tiles"]:
        rec(f"stonecutting_{out}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:kivi", "result": {"id": f"{NS}:{out}", "count": 1}})
    for out in ["aluminum_bricks", "aluminum_tiles"]:
        rec(f"stonecutting_{out}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:aluminum_storage", "result": {"id": f"{NS}:{out}", "count": 1}})

    # Xychorium colored families
    for c in XY_COLORS:
        gem = f"{NS}:xychorium_gem_{c}"
        rec(f"xychorium_storage_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["GGG", "GGG", "GGG"], "key": {"G": gem}, "result": {"id": f"{NS}:xychorium_storage_{c}", "count": 1}})
        rec(f"xychorium_gems_from_storage_{c}", {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [f"{NS}:xychorium_storage_{c}"], "result": {"id": gem, "count": 9}})

        rec(f"aluminum_bricks_cloud_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["AG", "GA"], "key": {"A": "#c:ingots/aluminum", "G": gem}, "result": {"id": f"{NS}:aluminum_bricks_cloud_{c}", "count": 2}})
        rec(f"aluminum_tiles_cloud_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["BB", "BB"], "key": {"B": f"{NS}:aluminum_bricks_cloud_{c}"}, "result": {"id": f"{NS}:aluminum_tiles_cloud_{c}", "count": 4}})
        rec(f"stonecutting_aluminum_pillar_{c}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:aluminum_bricks_cloud_{c}", "result": {"id": f"{NS}:aluminum_pillar_{c}", "count": 1}})
        rec(f"stonecutting_aluminum_trim_{c}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:aluminum_bricks_cloud_{c}", "result": {"id": f"{NS}:aluminum_trim_{c}", "count": 1}})

        rec(f"kivi_bricks_cloud_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["KG", "GK"], "key": {"K": f"{NS}:kivi", "G": gem}, "result": {"id": f"{NS}:kivi_bricks_cloud_{c}", "count": 2}})
        rec(f"kivi_tiles_cloud_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["BB", "BB"], "key": {"B": f"{NS}:kivi_bricks_cloud_{c}"}, "result": {"id": f"{NS}:kivi_tiles_cloud_{c}", "count": 4}})
        rec(f"stonecutting_kivi_pillar_{c}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:kivi_bricks_cloud_{c}", "result": {"id": f"{NS}:kivi_pillar_{c}", "count": 1}})
        rec(f"stonecutting_kivi_trim_{c}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:kivi_bricks_cloud_{c}", "result": {"id": f"{NS}:kivi_trim_{c}", "count": 1}})

        rec(f"inverted_bricks_cloud_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["GG", "GG"], "key": {"G": gem}, "result": {"id": f"{NS}:inverted_bricks_cloud_{c}", "count": 4}})
        rec(f"inverted_tiles_cloud_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["BB", "BB"], "key": {"B": f"{NS}:inverted_bricks_cloud_{c}"}, "result": {"id": f"{NS}:inverted_tiles_cloud_{c}", "count": 4}})
        rec(f"stonecutting_matte_xychorium_bricks_{c}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:inverted_bricks_cloud_{c}", "result": {"id": f"{NS}:matte_xychorium_bricks_{c}", "count": 1}})
        rec(f"stonecutting_matte_xychorium_bricks_shiny_{c}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:inverted_bricks_cloud_{c}", "result": {"id": f"{NS}:matte_xychorium_bricks_shiny_{c}", "count": 1}})
        rec(f"stonecutting_matte_xychorium_layers_shiny_{c}", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:inverted_bricks_cloud_{c}", "result": {"id": f"{NS}:matte_xychorium_layers_shiny_{c}", "count": 1}})

        rec(f"immortal_stone_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": [" G ", "GSG", " G "], "key": {"G": gem, "S": "minecraft:obsidian"}, "result": {"id": f"{NS}:immortal_stone_{c}", "count": 4}})
        rec(f"immortal_aluminum_{c}", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": [" G ", "GAG", " G "], "key": {"G": gem, "A": f"{NS}:aluminum_storage"}, "result": {"id": f"{NS}:immortal_aluminum_{c}", "count": 4}})

    # Torches (matching upstream: ingot -> 2, raw -> 4)
    rec("aluminum_torch", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["A", "S"], "key": {"A": "#c:ingots/aluminum", "S": "minecraft:stick"}, "result": {"id": f"{NS}:aluminum_torch", "count": 2}})
    rec("aluminum_torch_raw", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["A", "S"], "key": {"A": "#c:raw_materials/aluminum", "S": "minecraft:stick"}, "result": {"id": f"{NS}:aluminum_torch", "count": 4}})
    rec("copper_torch", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["C", "S"], "key": {"C": "minecraft:copper_ingot", "S": "minecraft:stick"}, "result": {"id": f"{NS}:copper_torch", "count": 2}})
    rec("copper_torch_raw", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["C", "S"], "key": {"C": "minecraft:raw_copper", "S": "minecraft:stick"}, "result": {"id": f"{NS}:copper_torch", "count": 4}})

    # Glass viewers (matching upstream recipes using flat vanilla ingredients)
    rec("glass_viewer", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": [" G ", "GXG", " G "], "key": {"G": "minecraft:glass", "X": f"{NS}:xychorium_gem_dark"}, "result": {"id": f"{NS}:glass_viewer", "count": 4}})
    rec("glass_viewer_reinforced", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["IG", "GI"], "key": {"I": "minecraft:iron_ingot", "G": "minecraft:glass"}, "result": {"id": f"{NS}:glass_viewer_reinforced", "count": 2}})
    rec("glass_viewer_glowing", {"type": "minecraft:crafting_shapeless", "category": "building", "ingredients": [f"{NS}:glass_viewer", "minecraft:glowstone_dust"], "result": {"id": f"{NS}:glass_viewer_glowing", "count": 1}})
    rec("glass_viewer_glowing_glow", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["GGG", "GLG", "GGG"], "key": {"G": "minecraft:glass", "L": "minecraft:glowstone"}, "result": {"id": f"{NS}:glass_viewer_glowing", "count": 8}})
    rec("glass_viewer_immortal", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["AOA", "ORO", "AOA"], "key": {"A": "#c:ingots/aluminum", "O": "minecraft:obsidian", "R": f"{NS}:glass_viewer_reinforced"}, "result": {"id": f"{NS}:glass_viewer_immortal", "count": 1}})
    rec("glass_viewer_phantom_chorus", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["GGG", "GCG", "GGG"], "key": {"G": "minecraft:glass", "C": "minecraft:chorus_fruit"}, "result": {"id": f"{NS}:glass_viewer_phantom", "count": 8}})
    rec("glass_viewer_phantom_membrane", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["GGG", "GMG", "GGG"], "key": {"G": "minecraft:glass", "M": "minecraft:phantom_membrane"}, "result": {"id": f"{NS}:glass_viewer_phantom", "count": 16}})
    rec("glass_viewer_phantom_dark", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["GGG", "GCG", "GGG"], "key": {"G": "minecraft:tinted_glass", "C": "minecraft:chorus_fruit"}, "result": {"id": f"{NS}:glass_viewer_phantom_dark", "count": 8}})
    rec("glass_viewer_phantom_glowing", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["GGG", "GCG", "GGG"], "key": {"G": f"{NS}:glass_viewer_glowing", "C": "minecraft:chorus_fruit"}, "result": {"id": f"{NS}:glass_viewer_phantom_glowing", "count": 8}})
    rec("glass_viewer_dark", {"type": "minecraft:crafting_shapeless", "category": "building", "ingredients": [f"{NS}:glass_viewer", "minecraft:amethyst_shard"], "result": {"id": f"{NS}:glass_viewer_dark", "count": 1}})
    rec("glass_viewer_rgb_white_base", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": [" G ", "GDG", " G "], "key": {"G": "minecraft:glass", "D": "minecraft:white_dye"}, "result": {"id": f"{NS}:glass_viewer_rgb_white", "count": 4}})
    rec("glass_viewer_rgb_glowing_white_base", {"type": "minecraft:crafting_shapeless", "category": "building", "ingredients": [f"{NS}:glass_viewer_rgb_white", "minecraft:glowstone_dust"], "result": {"id": f"{NS}:glass_viewer_rgb_glowing_white", "count": 1}})

    # Aurey base + glowing
    rec("aurey_block_matte_pink_base", {"type": "minecraft:crafting_shaped", "category": "building", "pattern": ["AAA", "ADA", "AAA"], "key": {"A": "#c:ingots/aluminum", "D": "minecraft:pink_dye"}, "result": {"id": f"{NS}:aurey_block_matte_pink", "count": 4}})
    rec("aurey_block_matte_glowing_pink_base", {"type": "minecraft:crafting_shapeless", "category": "building", "ingredients": [f"{NS}:aurey_block_matte_pink", "minecraft:glow_ink_sac"], "result": {"id": f"{NS}:aurey_block_matte_glowing_pink", "count": 1}})

    # Lamps (matching upstream shaped recipes)
    rec("lamp_lantern_white", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": [" A ", "GDG", "KXK"], "key": {"A": "#c:nuggets/aluminum", "D": "minecraft:white_dye", "G": "minecraft:glass", "K": f"{NS}:kivi", "X": "#c:gems/xychorium"}, "result": {"id": f"{NS}:lamp_lantern_white", "count": 2}})
    rec("stonecutting_lamp_cube_white", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:lamp_lantern_white", "result": {"id": f"{NS}:lamp_cube_white", "count": 1}})
    rec("stonecutting_lamp_flush_white", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:lamp_lantern_white", "result": {"id": f"{NS}:lamp_flush_white", "count": 1}})
    rec("stonecutting_lamp_pillar_white", {"type": "minecraft:stonecutting", "ingredient": f"{NS}:lamp_lantern_white", "result": {"id": f"{NS}:lamp_pillar_white", "count": 1}})
    rec("lamp_rgb_glowing_white", {"type": "minecraft:crafting_shaped", "category": "redstone", "pattern": ["GAG", "RLR", "GAG"], "key": {"G": "minecraft:glass", "A": "#c:ingots/aluminum", "R": "minecraft:redstone", "L": "minecraft:glowstone"}, "result": {"id": f"{NS}:lamp_rgb_glowing_white", "count": 1}})
    rec("lamp_rgb_glowing_inverted_white", {"type": "minecraft:crafting_shapeless", "category": "redstone", "ingredients": [f"{NS}:lamp_rgb_glowing_white", "minecraft:redstone_torch"], "result": {"id": f"{NS}:lamp_rgb_glowing_inverted_white", "count": 1}})

    # Per-dye convenience crafting for Aurey & RGB glass
    for d in DYE_COLORS:
        rec(f"aurey_matte_glowing_{d}", {"type": "minecraft:crafting_shapeless", "category": "building", "ingredients": ["minecraft:glow_ink_sac", f"{NS}:aurey_block_matte_{d}"], "result": {"id": f"{NS}:aurey_block_matte_glowing_{d}", "count": 1}})
        rec(f"aurey_fx_glowing_{d}", {"type": "minecraft:crafting_shapeless", "category": "building", "ingredients": ["minecraft:glow_ink_sac", f"{NS}:aurey_block_fx_{d}"], "result": {"id": f"{NS}:aurey_block_fx_glowing_{d}", "count": 1}})
        rec(f"glass_viewer_rgb_{d}", {"type": "minecraft:crafting_shapeless", "category": "building", "ingredients": [f"{NS}:glass_viewer", f"minecraft:{d}_dye"], "result": {"id": f"{NS}:glass_viewer_rgb_{d}", "count": 1}})
        rec(f"glass_viewer_rgb_glowing_{d}", {"type": "minecraft:crafting_shapeless", "category": "building", "ingredients": [f"{NS}:glass_viewer_rgb_{d}", "minecraft:glowstone_dust"], "result": {"id": f"{NS}:glass_viewer_rgb_glowing_{d}", "count": 1}})

    return count


# ---------------------------------------------------------------------------
# Creative tab (matches WorldCreativeTab)
# ---------------------------------------------------------------------------

def all_item_ids() -> list[str]:
    """Exact 326 item IDs (314 item-bearing blocks + 12 standalone items)."""
    items = [
        "aluminum_ingot", "aluminum_nugget", "lamp_cube", "lamp_pillar",
        "raw_aluminum", "test_block", "xychorium_gem",
    ] + [f"xychorium_gem_{c}" for c in XY_COLORS]

    blocks = [
        "aluminum_bricks", "aluminum_tiles", "aluminum_storage", "raw_aluminum_block",
        "aluminum_ore_stone", "aluminum_ore_deepslate", "aluminum_ore_kivi",
        "aluminum_torch", "copper_torch", "geyser",
        "kivi", "kivi_rajan", "smooth_kivi", "kivi_bricks", "kivi_tiles",
        "glass_viewer", "glass_viewer_dark", "glass_viewer_dire",
        "glass_viewer_glowing", "glass_viewer_glowing_clear", "glass_viewer_immortal",
        "glass_viewer_phantom", "glass_viewer_phantom_dark", "glass_viewer_phantom_glowing",
        "glass_viewer_reinforced", "glass_viewer_silicon", "lamp_pole",
    ]
    for c in XY_COLORS:
        blocks.extend([
            f"aluminum_bricks_cloud_{c}", f"aluminum_tiles_cloud_{c}",
            f"aluminum_pillar_{c}", f"aluminum_trim_{c}",
            f"kivi_bricks_cloud_{c}", f"kivi_tiles_cloud_{c}",
            f"kivi_pillar_{c}", f"kivi_trim_{c}",
            f"immortal_aluminum_{c}", f"immortal_stone_{c}",
            f"xychorium_storage_{c}",
            f"xychorium_ore_stone_{c}", f"xychorium_ore_deepslate_{c}", f"xychorium_ore_kivi_{c}",
            f"inverted_bricks_cloud_{c}", f"inverted_tiles_cloud_{c}",
            f"matte_xychorium_bricks_{c}", f"matte_xychorium_bricks_shiny_{c}",
            f"matte_xychorium_layers_shiny_{c}",
        ])
    for d in DYE_COLORS:
        blocks.extend([
            f"aurey_block_fx_{d}", f"aurey_block_fx_glowing_{d}",
            f"aurey_block_matte_{d}", f"aurey_block_matte_glowing_{d}",
            f"glass_viewer_rgb_{d}", f"glass_viewer_rgb_glowing_{d}",
            f"lamp_cube_{d}", f"lamp_flush_{d}", f"lamp_lantern_{d}",
            f"lamp_pillar_{d}", f"lamp_rgb_glowing_{d}", f"lamp_rgb_glowing_inverted_{d}",
        ])

    result = sorted(set(items + blocks))
    assert len(result) == 326, f"expected 326 items, got {len(result)}"
    return result


def generate_creative_tab(item_names: list[str]) -> None:
    wj(
        f"{NS}/horizon/creative_tab/xycraft_world_tab.json",
        {
            "title": "itemGroup.xycraft_world_tab",
            "icon": f"{NS}:xychorium_ore_stone_green",
            "items": [f"{NS}:{n}" for n in item_names],
        },
    )


# ---------------------------------------------------------------------------
# Clean-room procedural textures, block/item model overrides, blockstates, atlas
# ---------------------------------------------------------------------------

def _inner_cloud_element(tex_ref: str = "#cloud", *, lo: float = CLOUD_MIN, hi: float = CLOUD_MAX) -> dict:
    return {
        "from": [lo, lo, lo],
        "to": [hi, hi, hi],
        "shade": False,
        "faces": {f: {"texture": tex_ref, "cullface": f} for f in ("down", "up", "north", "south", "west", "east")},
    }


def _full_overlay_element(tex_ref: str = "#tex") -> dict:
    return {
        "from": [0, 0, 0],
        "to": [16, 16, 16],
        "faces": {f: {"texture": tex_ref, "cullface": f} for f in ("down", "up", "north", "south", "west", "east")},
    }


def _layered_cube_model(cloud_tex: str, overlay_tex: str, *, render_type: str = "minecraft:cutout") -> dict:
    return {
        "parent": "minecraft:block/block",
        "render_type": render_type,
        "textures": {
            "cloud": cloud_tex,
            "tex": overlay_tex,
            "particle": overlay_tex,
        },
        "elements": [_inner_cloud_element("#cloud"), _full_overlay_element("#tex")],
    }


def _pillar_model(cloud_tex: str, end_tex: str, side_tex: str, *, horizontal: bool = False) -> dict:
    rot = 180 if horizontal else 0
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "cloud": cloud_tex,
            "end": end_tex,
            "side": side_tex,
            "particle": side_tex,
        },
        "elements": [
            _inner_cloud_element("#cloud"),
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": {
                    "down": {"texture": "#end", "cullface": "down"},
                    "up": {"texture": "#end", "cullface": "up", "rotation": rot},
                    "north": {"texture": "#side", "cullface": "north"},
                    "south": {"texture": "#side", "cullface": "south"},
                    "west": {"texture": "#side", "cullface": "west"},
                    "east": {"texture": "#side", "cullface": "east"},
                },
            },
        ],
    }


def _cube_all_model(tex: str, *, render_type: str | None = None) -> dict:
    m: dict = {"parent": "minecraft:block/cube_all", "textures": {"all": tex}}
    if render_type:
        m["render_type"] = render_type
    return m


def _lamp_cube_model(cloud_tex: str) -> dict:
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "cloud": cloud_tex,
            "frame": f"{NS}:block/lamp_cube",
            "mount": f"{NS}:block/lamp_mount",
            "particle": cloud_tex,
        },
        "elements": [
            {
                "from": [4, 0, 4],
                "to": [12, 2, 12],
                "faces": {f: {"texture": "#mount"} for f in ("down", "up", "north", "south", "west", "east")},
            },
            {
                "from": [4.2, 2.02, 4.2],
                "to": [11.8, 9.98, 11.8],
                "shade": False,
                "faces": {f: {"texture": "#cloud"} for f in ("down", "up", "north", "south", "west", "east")},
            },
            {
                "from": [4, 2, 4],
                "to": [12, 10, 12],
                "faces": {f: {"texture": "#frame"} for f in ("down", "up", "north", "south", "west", "east")},
            },
        ],
    }


def _lamp_flush_model(cloud_tex: str, *, xl: bool = False) -> dict:
    inset = 1 if xl else 3
    hi = 16 - inset
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "cloud": cloud_tex,
            "frame": f"{NS}:block/{'lamp_flush_xl' if xl else 'lamp_flush'}",
            "mount": f"{NS}:block/{'lamp_mount_xl' if xl else 'lamp_mount'}",
            "particle": cloud_tex,
        },
        "elements": [
            {
                "from": [inset, 0, inset],
                "to": [hi, 1.5, hi],
                "faces": {f: {"texture": "#mount"} for f in ("down", "up", "north", "south", "west", "east")},
            },
            {
                "from": [inset + 0.52, 1.4, inset + 0.52],
                "to": [hi - 0.52, 3.0, hi - 0.52],
                "shade": False,
                "faces": {f: {"texture": "#cloud"} for f in ("down", "up", "north", "south", "west", "east")},
            },
        ],
    }


def _lamp_lantern_model(cloud_tex: str, *, hanging: bool = False) -> dict:
    y0 = 4 if hanging else 0
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "cloud": cloud_tex,
            "frame": f"{NS}:block/lamp_lantern",
            "mount": f"{NS}:block/lamp_mount",
            "particle": cloud_tex,
        },
        "elements": [
            {
                "from": [5, y0, 5],
                "to": [11, y0 + 1.5, 11],
                "faces": {f: {"texture": "#mount"} for f in ("down", "up", "north", "south", "west", "east")},
            },
            {
                "from": [5.5, y0 + 1.5, 5.5],
                "to": [10.5, y0 + 7.5, 10.5],
                "shade": False,
                "faces": {f: {"texture": "#cloud"} for f in ("down", "up", "north", "south", "west", "east")},
            },
            {
                "from": [4.5, y0 + 7.5, 4.5],
                "to": [11.5, y0 + 9, 11.5],
                "faces": {f: {"texture": "#mount"} for f in ("down", "up", "north", "south", "west", "east")},
            },
        ] + (
            [
                {
                    "from": [7.5, y0 + 9, 7.5],
                    "to": [8.5, 16, 8.5],
                    "faces": {f: {"texture": "#mount"} for f in ("down", "up", "north", "south", "west", "east")},
                }
            ]
            if hanging
            else []
        ),
    }


def _lamp_pillar_model(cloud_tex: str) -> dict:
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "cloud": cloud_tex,
            "frame": f"{NS}:block/lamp_pillar",
            "mount": f"{NS}:block/lamp_mount",
            "particle": cloud_tex,
        },
        "elements": [
            {
                "from": [5, 0, 5],
                "to": [11, 2, 11],
                "faces": {f: {"texture": "#mount"} for f in ("down", "up", "north", "south", "west", "east")},
            },
            {
                "from": [5.5, 2, 5.5],
                "to": [10.5, 14, 10.5],
                "shade": False,
                "faces": {f: {"texture": "#cloud"} for f in ("down", "up", "north", "south", "west", "east")},
            },
            {
                "from": [5, 14, 5],
                "to": [11, 16, 11],
                "faces": {f: {"texture": "#mount"} for f in ("down", "up", "north", "south", "west", "east")},
            },
        ],
    }


def _lamp_pole_model(cloud_tex: str) -> dict:
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "base": f"{NS}:block/lamp_pole_base",
            "cloud": cloud_tex,
            "particle": f"{NS}:block/lamp_pole_base",
        },
        "elements": [
            {
                "from": [6.5, 0, 6.5],
                "to": [9.5, 16, 9.5],
                "faces": {f: {"texture": "#base"} for f in ("down", "up", "north", "south", "west", "east")},
            },
            {
                "from": [6.4, 5, 6.4],
                "to": [9.6, 11, 9.6],
                "shade": False,
                "faces": {f: {"texture": "#cloud"} for f in ("north", "south", "west", "east")},
            },
        ],
    }


def _geyser_model() -> dict:
    # Matches GEYSER_SHAPE (0..16, 0..13, 0..16) with tapered upper rim.
    return {
        "parent": "minecraft:block/block",
        "textures": {
            "side": f"{NS}:block/geyser_side",
            "top": f"{NS}:block/geyser_top",
            "chunks": f"{NS}:block/geyser_chunks",
            "particle": f"{NS}:block/geyser_side",
        },
        "elements": [
            {
                "from": [0, 0, 0],
                "to": [16, 10, 16],
                "faces": {
                    "down": {"texture": "#side", "cullface": "down"},
                    "up": {"texture": "#chunks"},
                    "north": {"texture": "#side", "cullface": "north"},
                    "south": {"texture": "#side", "cullface": "south"},
                    "west": {"texture": "#side", "cullface": "west"},
                    "east": {"texture": "#side", "cullface": "east"},
                },
            },
            {
                "from": [2, 10, 2],
                "to": [14, 13, 14],
                "faces": {
                    "up": {"texture": "#top"},
                    "north": {"texture": "#chunks"},
                    "south": {"texture": "#chunks"},
                    "west": {"texture": "#chunks"},
                    "east": {"texture": "#chunks"},
                },
            },
        ],
    }


def _sided_direction_variants(model_id: str, xl_model_id: str | None = None) -> dict:
    rots = {
        "down": {},
        "up": {"x": 180},
        "north": {"x": 90, "y": 180},
        "south": {"x": 90},
        "west": {"x": 90, "y": 90},
        "east": {"x": 90, "y": 270},
    }
    variants = {}
    for d, rot in rots.items():
        if xl_model_id is not None:
            variants[f"direction={d},xl=false"] = {"model": model_id, **rot}
            variants[f"direction={d},xl=true"] = {"model": xl_model_id, **rot}
        else:
            variants[f"direction={d}"] = {"model": model_id, **rot}
    return {"variants": variants}


def _axis_variants(model_id: str, horiz_model_id: str | None = None) -> dict:
    hm = horiz_model_id or model_id
    return {
        "variants": {
            "axis=y": {"model": model_id},
            "axis=x": {"model": hm, "x": 90, "y": 90},
            "axis=z": {"model": hm, "x": 90},
        }
    }


def generate_clean_room_assets(item_names: list[str]) -> dict[str, int]:
    tex_dir = ASSETS_DIR / NS / "textures"
    generated_atlas_resources: set[str] = set()

    # 1. Procedural textures (0 upstream bytes)
    for c, (low, high) in XY_CLOUD_PALETTE.items():
        write_cloud_png(tex_dir / "block" / f"cloud_xy_{c}.png", low, high, alpha=255)
        generated_atlas_resources.add(f"{NS}:block/cloud_xy_{c}")

    for idx, d in enumerate(DYE_COLORS):
        low, high = _dye_palette(DYE_HEX[d])
        write_cloud_png(tex_dir / "block" / f"cloud_dye_{d}.png", low, high, alpha=255, phase=idx * 0.37)
        generated_atlas_resources.add(f"{NS}:block/cloud_dye_{d}")

        write_cloud_png(tex_dir / "block" / f"cloud_dye_glass_{d}.png", low, high, alpha=170, phase=idx * 0.23)
        generated_atlas_resources.add(f"{NS}:block/cloud_dye_glass_{d}")

        write_matte_dye_png(tex_dir / "block" / f"matte_dye_{d}.png", DYE_HEX[d])
        generated_atlas_resources.add(f"{NS}:block/matte_dye_{d}")

    write_gem_icon_png(tex_dir / "item" / "xychorium_gem_clean.png")

    models_written = 0
    bs_written = 0

    def wb(name: str, model: dict) -> None:
        nonlocal models_written
        wa(f"{NS}/models/block/{name}.json", model)
        models_written += 1

    def wbs(name: str, bs: dict) -> None:
        nonlocal bs_written
        wa(f"{NS}/blockstates/{name}.json", bs)
        bs_written += 1

    def wi(name: str, model: dict) -> None:
        wa(f"{NS}/models/item/{name}.json", model)

    # 2. Replace all 55 cloudfx-only models (plus horizontal pillar variants)
    for c in XY_COLORS:
        ct = f"{NS}:block/cloud_xy_{c}"
        for base in [
            "aluminum_bricks_cloud", "aluminum_tiles_cloud",
            "inverted_bricks_cloud", "inverted_tiles_cloud",
            "kivi_bricks_cloud", "kivi_tiles_cloud",
            "xychorium_ore_stone", "xychorium_ore_deepslate", "xychorium_ore_kivi",
        ]:
            wb(f"{base}_{c}", _layered_cube_model(ct, f"{NS}:block/{base}"))

        wb(f"aluminum_pillar_{c}", _pillar_model(ct, f"{NS}:block/aluminum_pillar_top", f"{NS}:block/aluminum_pillar"))
        wb(f"aluminum_pillar_{c}_horizontal", _pillar_model(ct, f"{NS}:block/aluminum_pillar_top", f"{NS}:block/aluminum_pillar", horizontal=True))
        wb(f"kivi_pillar_{c}", _pillar_model(ct, f"{NS}:block/kivi_pillar_top", f"{NS}:block/kivi_pillar"))
        wb(f"kivi_pillar_{c}_horizontal", _pillar_model(ct, f"{NS}:block/kivi_pillar_top", f"{NS}:block/kivi_pillar", horizontal=True))

        # 25 connected_textures + cloudfx XyColor blocks
        for base in ["aluminum_trim", "kivi_trim", "immortal_aluminum", "immortal_stone", "xychorium_storage"]:
            bname = f"{base}_{c}"
            wb(bname, _layered_cube_model(ct, f"{NS}:block/connected/{base}_single"))
            wbs(bname, {"variants": {"": {"model": f"{NS}:block/{bname}"}}})
            wi(bname, {"parent": f"{NS}:block/{bname}"})

    # 3. Single connected_textures blocks (13: 3 opaque + 10 glass viewers)
    for name in ["aluminum_storage", "kivi_rajan", "smooth_kivi"]:
        wb(name, _cube_all_model(f"{NS}:block/connected/{name}_single"))
    for name in [
        "glass_viewer", "glass_viewer_dark", "glass_viewer_dire",
        "glass_viewer_glowing", "glass_viewer_glowing_clear", "glass_viewer_immortal",
        "glass_viewer_phantom", "glass_viewer_phantom_dark", "glass_viewer_phantom_glowing",
        "glass_viewer_reinforced", "glass_viewer_silicon",
    ]:
        wb(name, _cube_all_model(f"{NS}:block/connected/{name}_single", render_type="minecraft:translucent"))

    # 4. Dye-colored Aurey, RGB Glass, RGB Lamps, Sided Lamps, Lamp Poles
    for d in DYE_COLORS:
        ct = f"{NS}:block/cloud_dye_{d}"
        gt = f"{NS}:block/cloud_dye_glass_{d}"
        mt = f"{NS}:block/matte_dye_{d}"

        for name in [f"aurey_block_fx_{d}", f"aurey_block_fx_glowing_{d}"]:
            wb(name, _layered_cube_model(ct, f"{NS}:block/connected/aurey_cloud_single"))
            wbs(name, {"variants": {"": {"model": f"{NS}:block/{name}"}}})
            wi(name, {"parent": f"{NS}:block/{name}"})

        for name in [f"aurey_block_matte_{d}", f"aurey_block_matte_glowing_{d}"]:
            wb(name, _cube_all_model(mt))
            wbs(name, {"variants": {"": {"model": f"{NS}:block/{name}"}}})
            wi(name, {"parent": f"{NS}:block/{name}"})

        for name in [f"glass_viewer_rgb_{d}", f"glass_viewer_rgb_glowing_{d}"]:
            wb(name, _layered_cube_model(gt, f"{NS}:block/connected/glass_viewer_rgb_single", render_type="minecraft:translucent"))
            wbs(name, {"variants": {"": {"model": f"{NS}:block/{name}"}}})
            wi(name, {"parent": f"{NS}:block/{name}"})

        for name in [f"lamp_rgb_glowing_{d}", f"lamp_rgb_glowing_inverted_{d}"]:
            wb(name, _layered_cube_model(ct, f"{NS}:block/connected/lamp_rgb_glowing_single"))
            wbs(name, {"variants": {"": {"model": f"{NS}:block/{name}"}}})
            wi(name, {"parent": f"{NS}:block/{name}"})

        # Sided lamps replacing neoforge:obj/composite
        cname = f"lamp_cube_{d}"
        wb(cname, _lamp_cube_model(ct))
        wbs(cname, _sided_direction_variants(f"{NS}:block/{cname}", f"{NS}:block/{cname}"))
        wi(cname, {"parent": f"{NS}:block/{cname}"})

        fname = f"lamp_flush_{d}"
        wb(fname, _lamp_flush_model(ct, xl=False))
        wb(f"{fname}_xl", _lamp_flush_model(ct, xl=True))
        wbs(fname, _sided_direction_variants(f"{NS}:block/{fname}", f"{NS}:block/{fname}_xl"))
        wi(fname, {"parent": f"{NS}:block/{fname}"})

        lname = f"lamp_lantern_{d}"
        wb(lname, _lamp_lantern_model(ct, hanging=False))
        wb(f"{lname}_hanging", _lamp_lantern_model(ct, hanging=True))
        wbs(
            lname,
            {
                "variants": {
                    "direction=up,xl=false": {"model": f"{NS}:block/{lname}_hanging"},
                    "direction=up,xl=true": {"model": f"{NS}:block/{lname}_hanging"},
                    "direction=down,xl=false": {"model": f"{NS}:block/{lname}"},
                    "direction=down,xl=true": {"model": f"{NS}:block/{lname}"},
                    "direction=north,xl=false": {"model": f"{NS}:block/{lname}"},
                    "direction=north,xl=true": {"model": f"{NS}:block/{lname}"},
                    "direction=south,xl=false": {"model": f"{NS}:block/{lname}"},
                    "direction=south,xl=true": {"model": f"{NS}:block/{lname}"},
                    "direction=west,xl=false": {"model": f"{NS}:block/{lname}"},
                    "direction=west,xl=true": {"model": f"{NS}:block/{lname}"},
                    "direction=east,xl=false": {"model": f"{NS}:block/{lname}"},
                    "direction=east,xl=true": {"model": f"{NS}:block/{lname}"},
                }
            },
        )
        wi(lname, {"parent": f"{NS}:block/{lname}"})

        pname = f"lamp_pillar_{d}"
        wb(pname, _lamp_pillar_model(ct))
        wbs(pname, _axis_variants(f"{NS}:block/{pname}"))
        wi(pname, {"parent": f"{NS}:block/{pname}"})

        plname = f"lamp_pole_{d}"
        wb(plname, _lamp_pole_model(ct))
        wbs(plname, _axis_variants(f"{NS}:block/{plname}"))

    # Base lamp_pole + geyser
    wb("lamp_pole", _lamp_pole_model(f"{NS}:block/cloud_dye_white"))
    wbs("lamp_pole", _axis_variants(f"{NS}:block/lamp_pole"))
    wi("lamp_pole", {"parent": f"{NS}:block/lamp_pole"})

    wb("geyser", _geyser_model())
    wbs("geyser", {"variants": {"": {"model": f"{NS}:block/geyser"}}})
    wi("geyser", {"parent": f"{NS}:block/geyser"})

    # 5. Clean-room standalone item models replacing neoforge:obj / neoforge:composite
    wi("xychorium_gem", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/xychorium_gem_clean"}})
    wi("lamp_cube", {"parent": f"{NS}:block/lamp_cube_white"})
    wi("lamp_pillar", {"parent": f"{NS}:block/lamp_pillar_white"})

    # 6. All 326 MC 26.4.1 `assets/xycraft_world/items/<id>.json` definitions
    for name in item_names:
        wa(
            f"{NS}/items/{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"}},
        )

    # 7. `assets/minecraft/atlases/blocks.json` — include every real jar block PNG + our procedural PNGs
    if JAR_PATH.exists():
        with zipfile.ZipFile(JAR_PATH) as z:
            for zn in sorted(z.namelist()):
                if zn.startswith(f"assets/{NS}/textures/block/") and zn.endswith(".png"):
                    res = zn.replace(f"assets/{NS}/textures/", "")[:-4]
                    generated_atlas_resources.add(f"{NS}:{res}")
    sources = [{"type": "minecraft:single", "resource": r} for r in sorted(generated_atlas_resources)]
    wa("minecraft/atlases/blocks.json", {"sources": sources})

    return {
        "models": models_written,
        "blockstates": bs_written,
        "items": len(item_names),
        "atlas_entries": len(sources),
        "procedural_pngs": 5 + 16 * 3 + 1,
    }


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if '[[jar]]' in manifest and 'id = "xycraft_world"' in manifest:
        print("[ARR] [[jar]] already wired in horizon-mod.toml")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/xycraft_world"])
    print(f"[ARR] Wired [[jar]] for {JAR_PATH.name} (take assets/xycraft_world)")


def main() -> None:
    # Rebuild clean-room mod/assets/ (ZERO upstream bytes copied)
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    # Rebuild clean-room Horizon 26.4.1 data/
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)

    item_names = all_item_ids()
    loot_n = generate_loot_tables()
    wg_n = generate_worldgen()
    tag_n = generate_tags()
    rec_n = generate_recipes()
    generate_creative_tab(item_names)
    asset_stats = generate_clean_room_assets(item_names)
    ensure_use_jar()
    print(
        f"[ARR_CLEAN_ROOM] loot={loot_n} worldgen={wg_n} tags={tag_n} recipes={rec_n} "
        f"creative_tab=1 models={asset_stats['models']} blockstates={asset_stats['blockstates']} "
        f"items={asset_stats['items']} pngs={asset_stats['procedural_pngs']} "
        f"atlas={asset_stats['atlas_entries']} (0 upstream assets copied)"
    )


if __name__ == "__main__":
    main()
