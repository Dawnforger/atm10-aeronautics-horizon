#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data for XyCraft World (`xycraft_world`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream assets (textures, models, sounds, lang) into mod/assets/ or .hmod.
- Client assets are wired via `[[jar]]` taking `["assets/xycraft_world"]` from the player's jar.
- Only owns `xycraft_world` (+ `minecraft`/`c` tags). Never emits foreign compat namespaces
  (`ae2`, `create`, `mekanism`, `neoforge`, `xycraft`).
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/xycraft_world-0.7.53.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
NS = "xycraft_world"

XY_COLORS = ["blue", "dark", "green", "light", "red"]
DYE_COLORS = [
    "black", "blue", "brown", "cyan", "gray", "green", "light_blue", "light_gray",
    "lime", "magenta", "orange", "pink", "purple", "red", "white", "yellow",
]


def wj(rel: str, obj: object) -> None:
    cc.write_json(DATA_DIR / rel, obj)


def loot_self(block_path: str, item_path: str | None = None) -> dict:
    """Horizon 26.4.1 block loot table dropping itself (or `item_path`)."""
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
    """Horizon 26.4.1 ore loot table: silk touch drops block, else Fortune ore_drops."""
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

    # Self-dropping aluminum & kivi & xychorium & immortal blocks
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
    for d in DYE_COLORS:
        self_blocks.extend(
            [
                f"aurey_block_fx_{d}", f"aurey_block_fx_glowing_{d}",
                f"aurey_block_matte_{d}", f"aurey_block_matte_glowing_{d}",
                f"glass_viewer_rgb_{d}", f"glass_viewer_rgb_glowing_{d}",
                f"lamp_cube_{d}", f"lamp_flush_{d}", f"lamp_lantern_{d}", f"lamp_pillar_{d}",
            ]
        )
    for p in sorted(self_blocks):
        add(p, loot_self(p))

    # RGB lamps drop white variant
    for d in DYE_COLORS:
        add(f"lamp_rgb_glowing_{d}", loot_self(f"lamp_rgb_glowing_{d}", "lamp_rgb_glowing_white"))
        add(
            f"lamp_rgb_glowing_inverted_{d}",
            loot_self(f"lamp_rgb_glowing_inverted_{d}", "lamp_rgb_glowing_inverted_white"),
        )

    return count


def ore_configured(size: int, targets: list[tuple[str, str]]) -> dict:
    """Horizon 26.4.1 flat `minecraft:ore` configured feature."""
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
    # Kivi stone
    wj(
        f"{NS}/worldgen/feature/ore_kivi.json",
        ore_configured(64, [(f"{NS}:kivi", "minecraft:base_stone_overworld")]),
    )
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

    # Aluminum ore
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

    # 5 Xychorium color ores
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


def generate_tags() -> int:
    count = 0

    def tag(rel: str, values: list[str]) -> None:
        nonlocal count
        wj(rel, {"replace": False, "values": sorted(set(values))})
        count += 1

    # Own namespace tags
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

    # minecraft tags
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

    # c: common tags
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


def generate_recipes() -> int:
    count = 0

    def rec(name: str, obj: dict) -> None:
        nonlocal count
        wj(f"{NS}/recipe/{name}.json", obj)
        count += 1

    # Smelting & blasting raw aluminum -> aluminum ingot (matches jar: 200t / 100t, 0.7 xp)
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
    rec(
        "aluminum_ingot_from_nuggets",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["NNN", "NNN", "NNN"],
            "key": {"N": "#c:nuggets/aluminum"},
            "result": {"id": f"{NS}:aluminum_ingot", "count": 1},
        },
    )
    rec(
        "aluminum_nuggets_from_ingot",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": ["#c:ingots/aluminum"],
            "result": {"id": f"{NS}:aluminum_nugget", "count": 9},
        },
    )
    rec(
        "aluminum_storage_from_ingots",
        {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "pattern": ["III", "III", "III"],
            "key": {"I": "#c:ingots/aluminum"},
            "result": {"id": f"{NS}:aluminum_storage", "count": 1},
        },
    )
    rec(
        "aluminum_ingots_from_storage",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:aluminum_storage"],
            "result": {"id": f"{NS}:aluminum_ingot", "count": 9},
        },
    )
    rec(
        "raw_aluminum_block_from_raw",
        {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "pattern": ["RRR", "RRR", "RRR"],
            "key": {"R": "#c:raw_materials/aluminum"},
            "result": {"id": f"{NS}:raw_aluminum_block", "count": 1},
        },
    )
    rec(
        "raw_aluminum_from_block",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:raw_aluminum_block"],
            "result": {"id": f"{NS}:raw_aluminum", "count": 9},
        },
    )

    # Kivi smelting & stonecutting
    rec(
        "smelting_smooth_kivi",
        {
            "type": "minecraft:smelting",
            "category": "blocks",
            "cookingtime": 200,
            "experience": 0.1,
            "ingredient": f"{NS}:kivi",
            "result": {"id": f"{NS}:smooth_kivi", "count": 1},
        },
    )
    for out in ["kivi_rajan", "kivi_bricks", "kivi_tiles"]:
        rec(
            f"stonecutting_{out}",
            {
                "type": "minecraft:stonecutting",
                "ingredient": f"{NS}:kivi",
                "result": {"id": f"{NS}:{out}", "count": 1},
            },
        )
    for out in ["aluminum_bricks", "aluminum_tiles"]:
        rec(
            f"stonecutting_{out}",
            {
                "type": "minecraft:stonecutting",
                "ingredient": f"{NS}:aluminum_storage",
                "result": {"id": f"{NS}:{out}", "count": 1},
            },
        )

    # Xychorium storage blocks & unpacking
    for c in XY_COLORS:
        rec(
            f"xychorium_storage_{c}",
            {
                "type": "minecraft:crafting_shaped",
                "category": "building",
                "pattern": ["GGG", "GGG", "GGG"],
                "key": {"G": f"{NS}:xychorium_gem_{c}"},
                "result": {"id": f"{NS}:xychorium_storage_{c}", "count": 1},
            },
        )
        rec(
            f"xychorium_gems_from_storage_{c}",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [f"{NS}:xychorium_storage_{c}"],
                "result": {"id": f"{NS}:xychorium_gem_{c}", "count": 9},
            },
        )
        # Immortal blocks
        rec(
            f"immortal_stone_{c}",
            {
                "type": "minecraft:crafting_shaped",
                "category": "building",
                "pattern": [" G ", "GSG", " G "],
                "key": {"G": f"{NS}:xychorium_gem_{c}", "S": "minecraft:obsidian"},
                "result": {"id": f"{NS}:immortal_stone_{c}", "count": 4},
            },
        )
        rec(
            f"immortal_aluminum_{c}",
            {
                "type": "minecraft:crafting_shaped",
                "category": "building",
                "pattern": [" G ", "GAG", " G "],
                "key": {"G": f"{NS}:xychorium_gem_{c}", "A": f"{NS}:aluminum_storage"},
                "result": {"id": f"{NS}:immortal_aluminum_{c}", "count": 4},
            },
        )

    # Torches
    rec(
        "aluminum_torch",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["A", "S"],
            "key": {"A": f"{NS}:aluminum_nugget", "S": "minecraft:stick"},
            "result": {"id": f"{NS}:aluminum_torch", "count": 4},
        },
    )
    rec(
        "copper_torch",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["C", "S"],
            "key": {"C": "minecraft:copper_ingot", "S": "minecraft:stick"},
            "result": {"id": f"{NS}:copper_torch", "count": 4},
        },
    )

    # Glass viewer base & glowing & immortal
    rec(
        "glass_viewer",
        {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "pattern": [" G ", "GXG", " G "],
            "key": {"G": "minecraft:glass", "X": f"{NS}:xychorium_gem_dark"},
            "result": {"id": f"{NS}:glass_viewer", "count": 4},
        },
    )
    rec(
        "glass_viewer_glowing",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "building",
            "ingredients": [f"{NS}:glass_viewer", "minecraft:glowstone_dust"],
            "result": {"id": f"{NS}:glass_viewer_glowing", "count": 1},
        },
    )
    rec(
        "glass_viewer_immortal",
        {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "pattern": [" O ", "OGO", " O "],
            "key": {"O": "minecraft:obsidian", "G": f"{NS}:glass_viewer"},
            "result": {"id": f"{NS}:glass_viewer_immortal", "count": 4},
        },
    )

    # RGB lamps & glowing aurey / RGB glass
    rec(
        "lamp_rgb_glowing_white",
        {
            "type": "minecraft:crafting_shaped",
            "category": "redstone",
            "pattern": ["RGB", "GLG", " W "],
            "key": {
                "R": f"{NS}:xychorium_gem_red",
                "G": f"{NS}:xychorium_gem_green",
                "B": f"{NS}:xychorium_gem_blue",
                "L": "minecraft:redstone_lamp",
                "W": f"{NS}:xychorium_gem_light",
            },
            "result": {"id": f"{NS}:lamp_rgb_glowing_white", "count": 4},
        },
    )
    rec(
        "lamp_rgb_glowing_inverted_white",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "redstone",
            "ingredients": [f"{NS}:lamp_rgb_glowing_white", "minecraft:redstone_torch"],
            "result": {"id": f"{NS}:lamp_rgb_glowing_inverted_white", "count": 1},
        },
    )
    for d in DYE_COLORS:
        rec(
            f"aurey_matte_glowing_{d}",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "building",
                "ingredients": ["minecraft:glow_ink_sac", f"{NS}:aurey_block_matte_{d}"],
                "result": {"id": f"{NS}:aurey_block_matte_glowing_{d}", "count": 1},
            },
        )
        rec(
            f"aurey_fx_glowing_{d}",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "building",
                "ingredients": ["minecraft:glow_ink_sac", f"{NS}:aurey_block_fx_{d}"],
                "result": {"id": f"{NS}:aurey_block_fx_glowing_{d}", "count": 1},
            },
        )
        rec(
            f"glass_viewer_rgb_{d}",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "building",
                "ingredients": [f"{NS}:glass_viewer", f"minecraft:{d}_dye"],
                "result": {"id": f"{NS}:glass_viewer_rgb_{d}", "count": 1},
            },
        )
        rec(
            f"glass_viewer_rgb_glowing_{d}",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "building",
                "ingredients": [f"{NS}:glass_viewer_rgb_{d}", "minecraft:glowstone_dust"],
                "result": {"id": f"{NS}:glass_viewer_rgb_glowing_{d}", "count": 1},
            },
        )

    return count


def ensure_use_jar() -> None:
    """Idempotently wire `[[jar]]` taking `assets/xycraft_world` (client-only ARR layer)."""
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if '[[jar]]' in manifest and 'id = "xycraft_world"' in manifest:
        print("[ARR] [[jar]] already wired in horizon-mod.toml")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/xycraft_world"])
    print(f"[ARR] Wired [[jar]] for {JAR_PATH.name} (take assets/xycraft_world)")


def main() -> None:
    # Ensure zero ARR assets ever exist inside mod/assets/
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        for child in list(assets_dir.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    assets_dir.mkdir(parents=True, exist_ok=True)

    # Rebuild clean-room Horizon 26.4.1 data/
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)

    loot_n = generate_loot_tables()
    wg_n = generate_worldgen()
    tag_n = generate_tags()
    rec_n = generate_recipes()
    ensure_use_jar()
    print(
        f"[ARR_CLEAN_ROOM] generated loot={loot_n} worldgen={wg_n} tags={tag_n} recipes={rec_n} (0 upstream assets copied)"
    )


if __name__ == "__main__":
    main()
