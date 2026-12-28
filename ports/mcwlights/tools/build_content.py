#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content descriptors for Macaw's Lights and Lamps (`mcwlights`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, blockstates, or lang files into mod/ or .hmod.
- Wires the player's local verified jar via `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` layer).
- Emits 100% clean-room:
  * `data/mcwlights/horizon/block/<id>.json` for all 140 blocks (templates, state_properties,
    state_light, hardness/resistance, real block sound IDs, cooking_fuel components).
  * `data/mcwlights/loot_table/blocks/*_slab.json` (4 clean-room 26.4.1 slab loot tables using
    `minecraft:match_block`, overriding the jar's legacy `minecraft:block_state_property`).
  * `data/mcwlights/horizon/creative_tab/mcwlights_tab.json` listing all 140 items.
  * `assets/mcwlights/items/<id>.json` (140 26.4.1 item model definition pointers to the jar's
    `mcwlights:item/<id>` model id — zero upstream asset bytes).
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mcw-lights-1.1.5-mc1.21.1neoforge.jar")
JAR_SHA512 = (
    "a6e1c4419b70a3f9225ad03daafca22c8a7da432ec4939b8029455927e3b4468"
    "3a20e89a3299da78f124d0438e188dad3735d2018a931ad4d553ec9d3b83a9ca"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mcwlights"

TAKE_PREFIXES = [
    "assets/mcwlights",
    "data/mcwlights",
    "data/minecraft/tags",
]

DYE_COLORS = [
    "white", "orange", "magenta", "light_blue",
    "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue",
    "brown", "green", "red", "black",
]

WOOD_TYPES = [
    "oak", "spruce", "birch", "jungle", "acacia",
    "dark_oak", "crimson", "warped", "mangrove", "cherry",
]
TIKI_WOOD_TYPES = WOOD_TYPES + ["bamboo"]
METALS = ["copper", "golden", "iron"]

# Complete clean-room structural registry (140 blocks matching BlockInit/ItemInit).
LANTERNS = [
    "bell_lantern", "chain_lantern", "covered_lantern", "cross_lantern",
    "festive_lantern", "striped_lantern", "tavern_lantern",
]
WALL_LANTERNS = [
    "bell_wall_lantern", "chain_wall_lantern", "covered_wall_lantern", "cross_wall_lantern",
    "festive_wall_lantern", "striped_wall_lantern", "tavern_wall_lantern", "wall_lantern",
]
GARDEN_LIGHTS = [
    "covered_garden_light", "garden_light", "round_garden_light",
    "striped_garden_light", "thin_garden_light", "tower_garden_light",
]
TORCHES = [
    "framed_torch", "iron_framed_torch", "reinforced_torch",
    "rustic_torch", "upgraded_torch",
]
SLABS = [
    "glowstone_slab", "redstone_lamp_slab", "sea_lantern_slab", "shroomlight_slab",
]
CHAINS = ["copper_chain", "golden_chain"]

FACING_PROP = {"type": "enum", "values": ["north", "south", "east", "west"]}
PART_PROP = {"type": "enum", "values": ["base", "bottom", "middle", "top"]}
FACE_PROP = {"type": "enum", "values": ["floor", "wall", "ceiling"]}
DYE_PROP = {"type": "enum", "values": DYE_COLORS}
BOOL_PROP = {"type": "boolean"}


def fuel_component() -> dict:
    return {"minecraft:cooking_fuel": {"burn_time": 300, "speed_multiplier": 1.0}}


def state_light(level: int) -> dict:
    return {"properties": ["lit"], "values": {"true": level}, "default": 0}


def build_block_specs() -> dict[str, dict]:
    specs: dict[str, dict] = {}

    # 1. Colored standing lamps (16): stackable, lit/powered, wood, light 15
    for c in DYE_COLORS:
        specs[f"{c}_lamp"] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"part": PART_PROP, "lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"part": "base", "lit": "true", "powered": "false"},
            "state_light": state_light(15),
        }

    # 2. Colored ceiling lights (16): hanging stackable, lit/powered, wood, light 15
    for c in DYE_COLORS:
        specs[f"{c}_ceiling_light"] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"part": PART_PROP, "lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"part": "base", "lit": "true", "powered": "false"},
            "state_light": state_light(15),
        }

    # 3. Colored paper lamps (16): short toggleable, wood, fuel 300, light 15
    for c in DYE_COLORS:
        specs[f"{c}_paper_lamp"] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"lit": "true", "powered": "false"},
            "state_light": state_light(15),
            "components": fuel_component(),
        }

    # 4. Tiki torches (11 normal light 15 + 11 soul light 10 = 22): fuel 300
    for w in TIKI_WOOD_TYPES:
        is_bamboo_like = w in ("bamboo", "cherry")
        props = {
            "hardness": 0.5 if is_bamboo_like else 1.5,
            "explosion_resistance": 1.0 if is_bamboo_like else 2.5,
            "sounds": "minecraft:bamboo_planks" if is_bamboo_like else "minecraft:oak_planks",
            "occludes": False,
        }
        for prefix, light in (("", 15), ("soul_", 10)):
            specs[f"{prefix}{w}_tiki_torch"] = {
                "template": "minecraft:stone",
                "properties": props,
                "state_properties": {"part": PART_PROP, "lit": BOOL_PROP, "powered": BOOL_PROP},
                "default_state": {"part": "base", "lit": "true", "powered": "false"},
                "state_light": state_light(light),
                "components": fuel_component(),
            }

    # 5. Street lamps (4): stackable tall
    for bid, light in (
        ("classic_street_lamp", 15),
        ("soul_classic_street_lamp", 10),
    ):
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"part": PART_PROP, "lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"part": "base", "lit": "true", "powered": "false"},
            "state_light": state_light(light),
        }

    for bid, light in (
        ("double_street_lamp", 15),
        ("soul_double_street_lamp", 10),
    ):
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {
                "part": PART_PROP,
                "lit": BOOL_PROP,
                "powered": BOOL_PROP,
                "facing": FACING_PROP,
            },
            "default_state": {"part": "base", "lit": "true", "powered": "false", "facing": "north"},
            "state_light": state_light(light),
        }

    # 6. Ceiling fan lights (10): short toggleable, wood, light 15
    for w in WOOD_TYPES:
        specs[f"{w}_ceiling_fan_light"] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"lit": "true", "powered": "false"},
            "state_light": state_light(15),
        }

    # 7. Garden lights (6) + lava lamp (1): short toggleable, metal, light 15
    for bid in GARDEN_LIGHTS + ["lava_lamp"]:
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:iron_block", "occludes": False},
            "state_properties": {"lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"lit": "true", "powered": "false"},
            "state_light": state_light(15),
        }

    # 8. Dyeable wall lamps (2): lit/powered/facing/dye_color, metal, light 15
    for bid in ("wall_lamp", "square_wall_lamp"):
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "sounds": "minecraft:iron_block", "occludes": False},
            "state_properties": {
                "lit": BOOL_PROP,
                "powered": BOOL_PROP,
                "facing": FACING_PROP,
                "dye_color": DYE_PROP,
            },
            "default_state": {
                "lit": "true",
                "powered": "false",
                "facing": "north",
                "dye_color": "white",
            },
            "state_light": state_light(15),
        }

    # 9. Candles & chandeliers (21 = 3 metals x 7 shapes)
    for m in METALS:
        for suffix, hard, res in (
            ("candle_holder", 1.5, 2.5),
            ("low_candle_holder", 1.5, 2.5),
            ("chandelier", 1.5, 2.5),
            ("small_chandelier", 1.5, 2.5),
        ):
            specs[f"{m}_{suffix}"] = {
                "template": "minecraft:stone",
                "properties": {"hardness": hard, "explosion_resistance": res, "sounds": "minecraft:iron_block", "occludes": False},
                "state_properties": {"lit": BOOL_PROP},
                "default_state": {"lit": "true"},
                "state_light": state_light(15),
            }
        for suffix in ("wall_candle_holder", "double_candle_holder", "triple_candle_holder"):
            specs[f"{m}_{suffix}"] = {
                "template": "minecraft:stone",
                "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "sounds": "minecraft:iron_block", "occludes": False},
                "state_properties": {"lit": BOOL_PROP, "facing": FACING_PROP},
                "default_state": {"lit": "true", "facing": "north"},
                "state_light": state_light(15),
            }

    # 10. Lanterns (7): vanilla lantern template (hanging + waterlogged), light 15
    for bid in LANTERNS:
        specs[bid] = {
            "template": "minecraft:lantern",
            "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "light": 15, "sounds": "minecraft:iron_block"},
        }

    # 11. Wall lanterns (8): directional, light 15
    for bid in WALL_LANTERNS:
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "light": 15, "sounds": "minecraft:iron_block", "occludes": False},
            "state_properties": {"facing": FACING_PROP},
            "default_state": {"facing": "north"},
        }

    # 12. Decorative torches (5): no collision, instabreak, face + facing, light 15
    for bid in TORCHES:
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 0.0, "explosion_resistance": 0.0, "light": 15, "sounds": "minecraft:oak_planks", "occludes": False},
            "collision_shapes": {"default": []},
            "state_properties": {"face": FACE_PROP, "facing": FACING_PROP},
            "default_state": {"face": "floor", "facing": "north"},
        }

    # 13. Light slabs (4): vanilla slab template, light 15
    for bid in SLABS:
        snd = "minecraft:shroomlight" if bid == "shroomlight_slab" else "minecraft:glass"
        specs[bid] = {
            "template": "minecraft:oak_slab",
            "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "light": 15, "sounds": snd},
        }

    # 14. Decorative chains (2): vanilla iron_chain template (MC 26.4.1 renamed chain -> iron_chain)
    for bid in CHAINS:
        specs[bid] = {
            "template": "minecraft:iron_chain",
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 6.0,
                "light": 0,
                "sounds": "minecraft:iron_chain",
                "requires_tool": True,
            },
        }

    assert len(specs) == 140, f"Expected 140 blocks, got {len(specs)}"
    return specs


def write_slab_loot_tables() -> int:
    """Emit 4 clean-room MC 26.4.1 slab loot tables using `minecraft:match_block`."""
    for bid in SLABS:
        table = {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": f"{NS}:{bid}",
                            "functions": [
                                {
                                    "function": "minecraft:set_count",
                                    "count": 2.0,
                                    "add": False,
                                    "conditions": [
                                        {
                                            "condition": "minecraft:match_block",
                                            "block": f"{NS}:{bid}",
                                            "properties": {"type": "double"},
                                        }
                                    ],
                                },
                                {"function": "minecraft:explosion_decay"},
                            ],
                        }
                    ],
                }
            ],
        }
        cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json", table)
    return len(SLABS)


def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    txt = manifest.read_text(encoding="utf-8")
    if JAR_SHA512 in txt and "[[jar]]" in txt:
        print("[ARR] [[jar]] layer already configured in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        raise FileNotFoundError(f"Source jar not found: {JAR_PATH}")
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    print(f"[ARR] Staged [[jar]] layer from {JAR_PATH.name}")


def main() -> None:
    ensure_use_jar()

    # Keep mod/data and mod/assets strictly clean-room & regenerated deterministically.
    import shutil
    for sub in (MOD_DIR / "data" / NS / "horizon", MOD_DIR / "data" / NS / "loot_table", MOD_DIR / "assets" / NS / "items"):
        if sub.exists():
            shutil.rmtree(sub)

    specs = build_block_specs()
    for bid, spec in sorted(specs.items()):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", spec)
        # Clean-room 26.4.1 item model definition pointer to jar model id
        cc.write_item_definition(MOD_DIR, NS, bid, f"{NS}:item/{bid}")

    loot_count = write_slab_loot_tables()

    # Clean-room creative tab listing all 140 items
    tab = {
        "title": "Macaw's Lights and Lamps",
        "icon": f"{NS}:lava_lamp",
        "items": [f"{NS}:{bid}" for bid in sorted(specs)],
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "lights_tab.json", tab)

    # Sanity check: ensure zero forbidden upstream asset files were copied into mod/assets/
    for forbidden in ("textures", "models", "sounds", "lang", "blockstates"):
        p = MOD_DIR / "assets" / NS / forbidden
        assert not p.exists(), f"ARR violation: found {p} in mod/assets/"

    print(f"[ARR_USE_JAR] Generated {len(specs)} blocks, {len(specs)} item defs, {loot_count} slab loot overrides, 1 creative tab")


if __name__ == "__main__":
    main()
