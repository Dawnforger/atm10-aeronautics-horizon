#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Domum Ornamentum from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (GPL-3.0).
Outputs Horizon 26.4.1-normalized assets, block/creative_tab declarations,
loot tables (26.4.1 `loot_26` format), crafting recipes, expanded tags,
advancements, and Architects Cutter recipe data.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/domum-ornamentum-1.0.236-snapshot-main.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "domum_ornamentum"

# All 100 blocks grouped cleanly with exact Horizon 26.4.1 templates & properties.
# Remember: "sounds" MUST be a real block ID (e.g., "minecraft:oak_planks", "minecraft:stone", "minecraft:white_wool").
BRICK_BLOCKS = [
    "beige_bricks",
    "beige_stone_bricks",
    "brown_bricks",
    "brown_stone_bricks",
    "cream_bricks",
    "cream_stone_bricks",
    "roan_bricks",
    "roan_stone_bricks",
    "sand_bricks",
    "sand_stone_bricks",
]

ALL_BRICK_BLOCKS = ["dark_brick", "light_brick"]
ALL_BRICK_STAIRS = ["dark_brick_stair", "light_brick_stair"]

EXTRA_BLOCKS_WOOD = ["cactus_extra", "green_cactus_extra", "paper_extra", "white_paper_extra"]
EXTRA_BLOCKS_HAY = ["wheat_extra"]
EXTRA_BLOCKS_STONE = [
    "black_brick_extra",
    "blue_brick_extra",
    "blue_cobblestone_extra",
    "brick_extra",
    "brown_brick_extra",
    "cobblestone_extra",
    "cyan_brick_extra",
    "gray_brick_extra",
    "green_brick_extra",
    "green_cobblestone_extra",
    "light_blue_brick_extra",
    "light_gray_brick_extra",
    "lime_brick_extra",
    "magenta_brick_extra",
    "mossy_cobblestone_extra",
    "orange_brick_extra",
    "pink_brick_extra",
    "purple_brick_extra",
    "purple_cobblestone_extra",
    "red_brick_extra",
    "white_brick_extra",
    "yellow_brick_extra",
]

FLOATING_CARPETS = [
    "black_floating_carpet",
    "blue_floating_carpet",
    "brown_floating_carpet",
    "cyan_floating_carpet",
    "gray_floating_carpet",
    "green_floating_carpet",
    "light_blue_floating_carpet",
    "light_gray_floating_carpet",
    "lime_floating_carpet",
    "magenta_floating_carpet",
    "orange_floating_carpet",
    "pink_floating_carpet",
    "purple_floating_carpet",
    "red_floating_carpet",
    "white_floating_carpet",
    "yellow_floating_carpet",
]

FRAMED_LIGHTS = [
    "center_light",
    "crossed_light",
    "fancy_light",
    "four_light",
    "framed_light",
    "horizontal_light",
    "vertical_light",
]

DIRECTIONAL_TIMBER_FRAMES = [
    "double_crossed",
    "down_gated",
    "framed",
    "horizontal_plain",
    "one_crossed_lr",
    "one_crossed_rl",
    "plain",
    "side_framed",
    "side_framed_horizontal",
    "up_gated",
]

SHINGLES = [
    "shingle",
    "shingle_flat",
    "shingle_flat_lower",
    "shingle_steep",
    "shingle_steep_lower",
]

PILLARS = ["blockpillar", "blockypillar", "squarepillar"]

PAPER_WALLS = ["blockpaperwall", "blocktiledpaperwall"]

PANEL_AND_TRAPDOOR_TYPES = [
    "boss",
    "coffer",
    "full",
    "horizontal_bars",
    "horizontally_squiggly_striped",
    "horizontally_striped",
    "moulding",
    "port_manteau",
    "porthole",
    "roundel",
    "slot",
    "vertical_bars",
    "vertically_squiggly_striped",
    "vertically_striped",
    "waffle",
]

FANCY_TYPES = ["creeper", "full"]
VANILLA_DOOR_TYPES = ["full", "port_manteau", "vertically_striped", "waffle"]
POST_TYPES = ["double", "heavy", "pinched", "plain", "quad", "turned"]

# Missing block.<ns>.<id> lang keys (upstream jar relied on dynamic Java name.format strings).
MISSING_BLOCK_LANG_NAMES: dict[str, str] = {
    "black_brick_extra": "Black Brick Extra",
    "blockpaperwall": "Framed Pane",
    "blockpillar": "Round Pillar",
    "blocktiledpaperwall": "Tiled Pane",
    "blockypillar": "Voxel Pillar",
    "blue_brick_extra": "Blue Brick Extra",
    "blue_cobblestone_extra": "Blue Cobblestone Extra",
    "brick_extra": "Brick Extra",
    "brown_brick_extra": "Brown Brick Extra",
    "cactus_extra": "Cactus Extra",
    "center_light": "Center Framed Light",
    "cobblestone_extra": "Cobblestone Extra",
    "crossed_light": "Crossed Framed Light",
    "cyan_brick_extra": "Cyan Brick Extra",
    "dark_brick": "Dark Brick",
    "dark_brick_stair": "Dark Brick Stairs",
    "double_crossed": "Double Crossed Timber Frame",
    "down_gated": "Down Gated Timber Frame",
    "dynamic_timberframe": "Dynamic Timber Frame",
    "fancy_door": "Fancy Door",
    "fancy_light": "Fancy Framed Light",
    "fancy_trapdoors": "Fancy Trapdoor",
    "four_light": "Four Framed Light",
    "framed": "Framed Timber Frame",
    "framed_light": "Framed Light",
    "gray_brick_extra": "Gray Brick Extra",
    "green_brick_extra": "Green Brick Extra",
    "green_cactus_extra": "Green Cactus Extra",
    "green_cobblestone_extra": "Green Cobblestone Extra",
    "horizontal_light": "Horizontal Framed Light",
    "horizontal_plain": "Horizontal Plain Timber Frame",
    "light_blue_brick_extra": "Light Blue Brick Extra",
    "light_brick": "Light Brick",
    "light_brick_stair": "Light Brick Stairs",
    "light_gray_brick_extra": "Light Gray Brick Extra",
    "lime_brick_extra": "Lime Brick Extra",
    "magenta_brick_extra": "Magenta Brick Extra",
    "mossy_cobblestone_extra": "Mossy Cobblestone Extra",
    "one_crossed_lr": "Left-Right Crossed Timber Frame",
    "one_crossed_rl": "Right-Left Crossed Timber Frame",
    "orange_brick_extra": "Orange Brick Extra",
    "panel": "Panel",
    "paper_extra": "Paper Extra",
    "pink_brick_extra": "Pink Brick Extra",
    "plain": "Plain Timber Frame",
    "post": "Post",
    "purple_brick_extra": "Purple Brick Extra",
    "purple_cobblestone_extra": "Purple Cobblestone Extra",
    "red_brick_extra": "Red Brick Extra",
    "shingle": "Shingles",
    "shingle_flat": "Flat Shingles",
    "shingle_flat_lower": "Flat Lower Shingles",
    "shingle_slab": "Shingle Slab",
    "shingle_steep": "Steep Shingles",
    "shingle_steep_lower": "Steep Lower Shingles",
    "side_framed": "Side Framed Timber Frame",
    "side_framed_horizontal": "Side Horizontal Timber Frame",
    "squarepillar": "Square Pillar",
    "up_gated": "Up Gated Timber Frame",
    "vanilla_doors_compat": "Door",
    "vanilla_fence_compat": "Fence",
    "vanilla_fence_gate_compat": "Fence Gate",
    "vanilla_slab_compat": "Slab",
    "vanilla_stairs_compat": "Stairs",
    "vanilla_trapdoors_compat": "Trapdoor",
    "vanilla_wall_compat": "Wall",
    "vertical_light": "Vertical Framed Light",
    "wheat_extra": "Wheat Extra",
    "white_brick_extra": "White Brick Extra",
    "white_paper_extra": "White Paper Extra",
    "yellow_brick_extra": "Yellow Brick Extra",
}

# Item models whose upstream `*_spec` parents have no elements and rely on legacy 1.21.1 overrides.
ITEM_OVERRIDE_DEFAULTS: dict[str, str] = {
    "assets/domum_ornamentum/models/item/fancy_door.json": "domum_ornamentum:item/door/fancy/door_full_spec",
    "assets/domum_ornamentum/models/item/fancy_trapdoors.json": "domum_ornamentum:block/trapdoor/fancy/trapdoor_full_spec",
    "assets/domum_ornamentum/models/item/panel.json": "domum_ornamentum:block/panel/panel_full_spec",
    "assets/domum_ornamentum/models/item/post.json": "domum_ornamentum:block/post/post_plain_spec",
    "assets/domum_ornamentum/models/item/vanilla_doors_compat.json": "domum_ornamentum:item/door/door_full_spec",
    "assets/domum_ornamentum/models/item/vanilla_trapdoors_compat.json": "domum_ornamentum:block/trapdoor/trapdoor_full_spec",
}

# Replace NeoForge/Common `#c:` tags with vanilla equivalents so zero dangling tags remain.
C_TAG_EXPANSIONS: dict[str, list[str]] = {
    "#c:cobblestones": [
        "minecraft:cobblestone",
        "minecraft:mossy_cobblestone",
        "minecraft:cobbled_deepslate",
        "minecraft:blackstone",
    ],
    "#c:end_stones": ["minecraft:end_stone"],
    "#c:glass_blocks": [
        "minecraft:glass",
        "minecraft:white_stained_glass",
        "minecraft:orange_stained_glass",
        "minecraft:magenta_stained_glass",
        "minecraft:light_blue_stained_glass",
        "minecraft:yellow_stained_glass",
        "minecraft:lime_stained_glass",
        "minecraft:pink_stained_glass",
        "minecraft:gray_stained_glass",
        "minecraft:light_gray_stained_glass",
        "minecraft:cyan_stained_glass",
        "minecraft:purple_stained_glass",
        "minecraft:blue_stained_glass",
        "minecraft:brown_stained_glass",
        "minecraft:green_stained_glass",
        "minecraft:red_stained_glass",
        "minecraft:black_stained_glass",
        "minecraft:tinted_glass",
    ],
    "#c:netherracks": ["minecraft:netherrack"],
    "#c:obsidians": ["minecraft:obsidian", "minecraft:crying_obsidian"],
    "#c:sandstone/blocks": [
        "minecraft:sandstone",
        "minecraft:chiseled_sandstone",
        "minecraft:cut_sandstone",
        "minecraft:smooth_sandstone",
        "minecraft:red_sandstone",
        "minecraft:chiseled_red_sandstone",
        "minecraft:cut_red_sandstone",
        "minecraft:smooth_red_sandstone",
    ],
    "#c:stones": [
        "minecraft:stone",
        "minecraft:granite",
        "minecraft:diorite",
        "minecraft:andesite",
        "minecraft:deepslate",
        "minecraft:tuff",
        "minecraft:calcite",
        "minecraft:smooth_basalt",
    ],
    "#c:storage_blocks": [
        "minecraft:iron_block",
        "minecraft:gold_block",
        "minecraft:diamond_block",
        "minecraft:emerald_block",
        "minecraft:lapis_block",
        "minecraft:redstone_block",
        "minecraft:copper_block",
        "minecraft:coal_block",
        "minecraft:quartz_block",
        "minecraft:amethyst_block",
        "minecraft:netherite_block",
    ],
}


def build_block_specs() -> dict[str, dict]:
    """Return Horizon 26.4.1 block declaration JSON for all 100 Domum Ornamentum blocks."""
    specs: dict[str, dict] = {}

    specs["architectscutter"] = {
        "template": "minecraft:stonecutter",
        "item": True,
        "properties": {
            "hardness": 3.5,
            "explosion_resistance": 3.5,
            "requires_tool": True,
            "sounds": "minecraft:stone",
        },
    }

    for b in ["blockbarreldeco_onside", "blockbarreldeco_standing"]:
        specs[b] = {
            "template": "minecraft:oak_planks",
            "item": True,
            "state_properties": {
                "facing": {"type": "enum", "values": ["north", "south", "east", "west"]}
            },
            "default_state": {"facing": "north"},
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:oak_planks",
            },
            "shapes": {"default": [[0.0625, 0.0, 0.0625, 0.9375, 0.9375, 0.9375]]},
        }

    for b in BRICK_BLOCKS + ALL_BRICK_BLOCKS:
        specs[b] = {
            "template": "minecraft:bricks",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:stone",
            },
        }

    for b in ALL_BRICK_STAIRS:
        specs[b] = {
            "template": "minecraft:stone_brick_stairs",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:stone",
            },
        }

    for b in EXTRA_BLOCKS_WOOD:
        specs[b] = {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:oak_planks",
            },
        }

    for b in EXTRA_BLOCKS_HAY:
        specs[b] = {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:hay_block",
            },
        }

    for b in EXTRA_BLOCKS_STONE:
        specs[b] = {
            "template": "minecraft:bricks",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:stone",
            },
        }

    for b in FLOATING_CARPETS:
        specs[b] = {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 0.1,
                "explosion_resistance": 0.1,
                "sounds": "minecraft:white_wool",
            },
            "shapes": {"default": [[0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]]},
            "collision_shapes": {"default": [[0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]]},
        }

    for b in FRAMED_LIGHTS:
        specs[b] = {
            "template": "minecraft:glowstone",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "light": 15,
                "sounds": "minecraft:oak_planks",
            },
        }

    for b in DIRECTIONAL_TIMBER_FRAMES:
        specs[b] = {
            "template": "minecraft:oak_planks",
            "item": True,
            "state_properties": {
                "facing": {"type": "enum", "values": ["down", "east", "north", "south", "up", "west"]}
            },
            "default_state": {"facing": "north"},
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:oak_planks",
            },
        }

    specs["dynamic_timberframe"] = {
        "template": "minecraft:oak_planks",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 1.0,
            "sounds": "minecraft:oak_planks",
        },
    }

    for b in SHINGLES:
        specs[b] = {
            "template": "minecraft:oak_stairs",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:oak_planks",
            },
        }

    specs["shingle_slab"] = {
        "template": "minecraft:oak_planks",
        "item": True,
        "state_properties": {
            "facing": {"type": "enum", "values": ["east", "north", "south", "west"]},
            "shape": {
                "type": "enum",
                "values": ["curved", "four_way", "one_way", "three_way", "top", "two_way"],
            },
        },
        "default_state": {"facing": "north", "shape": "top"},
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 1.0,
            "sounds": "minecraft:oak_planks",
        },
        "shapes": {"default": [[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]},
    }

    for b in PAPER_WALLS:
        specs[b] = {
            "template": "minecraft:glass_pane",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:oak_planks",
            },
        }

    for b in PILLARS:
        specs[b] = {
            "template": "minecraft:oak_planks",
            "item": True,
            "state_properties": {
                "column": {
                    "type": "enum",
                    "values": ["full_pillar", "pillar_base", "pillar_capital", "pillar_column"],
                }
            },
            "default_state": {"column": "full_pillar"},
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 1.0,
                "sounds": "minecraft:stone",
            },
            "shapes": {"default": [[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]]},
        }

    specs["post"] = {
        "template": "minecraft:oak_planks",
        "item": True,
        "state_properties": {
            "conditional": {"type": "boolean"},
            "facing": {"type": "enum", "values": ["down", "east", "north", "south", "up", "west"]},
            "type": {"type": "enum", "values": POST_TYPES},
        },
        "default_state": {"conditional": "false", "facing": "up", "type": "plain"},
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
        },
        "shapes": {"default": [[0.3125, 0.0, 0.3125, 0.6875, 1.0, 0.6875]]},
    }

    specs["panel"] = {
        "template": "minecraft:oak_trapdoor",
        "item": True,
        "state_properties": {"type": {"type": "enum", "values": PANEL_AND_TRAPDOOR_TYPES}},
        "default_state": {"type": "full"},
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
        },
    }

    specs["fancy_door"] = {
        "template": "minecraft:oak_door",
        "item": True,
        "state_properties": {"type": {"type": "enum", "values": FANCY_TYPES}},
        "default_state": {"type": "full"},
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
        },
    }

    specs["vanilla_doors_compat"] = {
        "template": "minecraft:oak_door",
        "item": True,
        "state_properties": {"type": {"type": "enum", "values": VANILLA_DOOR_TYPES}},
        "default_state": {"type": "full"},
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
        },
    }

    specs["fancy_trapdoors"] = {
        "template": "minecraft:oak_trapdoor",
        "item": True,
        "state_properties": {"type": {"type": "enum", "values": FANCY_TYPES}},
        "default_state": {"type": "full"},
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
        },
    }

    specs["vanilla_trapdoors_compat"] = {
        "template": "minecraft:oak_trapdoor",
        "item": True,
        "state_properties": {"type": {"type": "enum", "values": PANEL_AND_TRAPDOOR_TYPES}},
        "default_state": {"type": "full"},
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
        },
    }

    specs["vanilla_fence_compat"] = {
        "template": "minecraft:oak_fence",
        "item": True,
        "properties": {"hardness": 2.0, "explosion_resistance": 3.0, "sounds": "minecraft:oak_planks"},
    }
    specs["vanilla_fence_gate_compat"] = {
        "template": "minecraft:oak_fence_gate",
        "item": True,
        "properties": {"hardness": 2.0, "explosion_resistance": 3.0, "sounds": "minecraft:oak_planks"},
    }
    specs["vanilla_slab_compat"] = {
        "template": "minecraft:oak_slab",
        "item": True,
        "properties": {"hardness": 2.0, "explosion_resistance": 3.0, "sounds": "minecraft:oak_planks"},
    }
    specs["vanilla_stairs_compat"] = {
        "template": "minecraft:oak_stairs",
        "item": True,
        "properties": {"hardness": 2.0, "explosion_resistance": 3.0, "sounds": "minecraft:oak_planks"},
    }
    specs["vanilla_wall_compat"] = {
        "template": "minecraft:cobblestone_wall",
        "item": True,
        "properties": {"hardness": 2.0, "explosion_resistance": 3.0, "sounds": "minecraft:stone"},
    }

    assert len(specs) == 100, f"Expected 100 DO blocks, got {len(specs)}"
    return specs


def loot_condition_26(condition: dict) -> dict:
    """Convert 1.21.1 loot condition to Horizon 26.4.1 format."""
    kind = condition.get("condition")
    if kind == "minecraft:block_state_property":
        return {
            "type": "minecraft:match_block",
            "blocks": condition["block"],
            "state": condition.get("properties", {}),
        }
    out = {"type": kind}
    for key, value in condition.items():
        if key == "term":
            out[key] = loot_condition_26(value)
        elif key == "terms":
            out[key] = [loot_condition_26(c) for c in value]
        elif key != "condition":
            out[key] = loot_26(value)
    return out


def loot_26(node):
    """Convert 1.21.1 loot table JSON to Horizon 26.4.1 codec format."""
    if isinstance(node, list):
        return [loot_26(n) for n in node]
    if isinstance(node, float) and node.is_integer():
        return int(node)
    if not isinstance(node, dict):
        return node
    out = {}
    for key, value in node.items():
        if key == "conditions":
            conditions = [loot_condition_26(c) for c in value]
            out["condition"] = (
                conditions[0]
                if len(conditions) == 1
                else {"type": "minecraft:all_of", "terms": conditions}
            )
        elif key == "functions":
            mods = []
            for f in value:
                if not isinstance(f, dict):
                    continue
                # Horizon doesn't have DO's custom data component type `domum_ornamentum:texture_data`.
                if f.get("function") == "minecraft:copy_components":
                    inc = [c for c in f.get("include", []) if c != f"{NS}:texture_data"]
                    if not inc:
                        continue
                    f = dict(f, include=inc)
                mods.append(loot_26({("type" if k == "function" else k): v for k, v in f.items()}))
            if mods:
                out["modifier"] = mods
        elif key == "bonus_rolls" and not value:
            continue
        else:
            out[key] = loot_26(value)
    return out


def flatten_ingredient(ing):
    """Convert a 1.21.1 recipe ingredient object to MC 26.4.1 flat string format."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [flatten_ingredient(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing:
            return ing["item"]
        if "tag" in ing:
            t = ing["tag"]
            return t if t.startswith("#") else f"#{t}"
    return ing


def flatten_recipe(recipe: dict) -> dict:
    """Flatten recipe `key` and `ingredients` values to MC 26.4.1 flat strings."""
    out = dict(recipe)
    if isinstance(out.get("key"), dict):
        out["key"] = {k: flatten_ingredient(v) for k, v in out["key"].items()}
    if isinstance(out.get("ingredients"), list):
        out["ingredients"] = [flatten_ingredient(v) for v in out["ingredients"]]
    return out


def normalize_blockstate_rotations(bs: dict) -> dict:
    """Normalize blockstate x/y/z rotations into canonical {0, 90, 180, 270} degrees."""
    def norm_entry(e):
        if isinstance(e, list):
            return [norm_entry(x) for x in e]
        if not isinstance(e, dict):
            return e
        out = dict(e)
        for ax in ("x", "y", "z"):
            if ax in out and isinstance(out[ax], (int, float)):
                out[ax] = int(out[ax]) % 360
        return out

    res = dict(bs)
    if "variants" in res and isinstance(res["variants"], dict):
        res["variants"] = {k: norm_entry(v) for k, v in res["variants"].items()}
    if "multipart" in res and isinstance(res["multipart"], list):
        parts = []
        for part in res["multipart"]:
            p = dict(part)
            if "apply" in p:
                p["apply"] = norm_entry(p["apply"])
            parts.append(p)
        res["multipart"] = parts
    return res


def rewrite_c_strings(node):
    """Rewrite NeoForge/c `tag: c:strings` references to `item: minecraft:string`."""
    if isinstance(node, list):
        return [rewrite_c_strings(x) for x in node]
    if isinstance(node, dict):
        if node == {"tag": "c:strings"}:
            return {"item": "minecraft:string"}
        if node == {"items": "#c:strings"}:
            return {"items": "minecraft:string"}
        return {k: rewrite_c_strings(v) for k, v in node.items()}
    return node


def resolve_model_dict(z: zipfile.ZipFile, model_ref: str) -> dict:
    """Load and merge parent textures/elements for a model reference inside the jar."""
    if ":" in model_ref:
        ns, path = model_ref.split(":", 1)
    else:
        ns, path = "minecraft", model_ref
    if ns != NS:
        return {"parent": model_ref, "textures": {}, "elements": []}
    jpath = f"assets/{ns}/models/{path}.json"
    if jpath not in z.namelist():
        return {"textures": {}, "elements": []}
    data = json.loads(z.read(jpath).decode("utf-8"))
    parent_data = {}
    if "parent" in data:
        parent_data = resolve_model_dict(z, data["parent"])
    textures = dict(parent_data.get("textures", {}))
    textures.update(data.get("textures", {}))
    elements = data.get("elements", parent_data.get("elements", []))
    out = dict(parent_data)
    out.update(data)
    out["textures"] = textures
    out["elements"] = elements
    out.pop("loader", None)
    return out


def expand_composite_model(z: zipfile.ZipFile, model: dict) -> dict:
    """Flatten a `neoforge:composite` block model into a plain vanilla JSON model."""
    children = model.get("children", {})
    base_raw = children.get("block", {})
    overlay_raw = children.get("overlay", {})

    base = resolve_model_dict(z, base_raw["parent"]) if "parent" in base_raw else dict(base_raw)
    base_textures = dict(base.get("textures", {}))
    base_elements = list(base.get("elements", []))

    # Normalize textures: drop unresolved empty keys, ensure particle set.
    merged_textures = {}
    for k, v in base_textures.items():
        merged_textures[k] = v
    overlay_textures = dict(overlay_raw.get("textures", {}))
    remap = {}
    for k, v in overlay_textures.items():
        nk = f"ov_{k}"
        remap[f"#{k}"] = f"#{nk}"
        merged_textures[nk] = v
    for k, v in model.get("textures", {}).items():
        merged_textures[k] = v

    # Keep base elements plus slightly inflated overlay elements to prevent z-fighting.
    merged_elements = list(base_elements)
    if not merged_elements and overlay_raw.get("elements"):
        # When the base model resolves outside the jar (e.g., minecraft:block/stairs), synthesize
        # a solid backing cube under each overlay element using the base `#side`/`#top`/`#bottom` textures.
        base_tex = "side" if "side" in merged_textures else ("0" if "0" in merged_textures else None)
        if base_tex is not None:
            for elem in overlay_raw.get("elements", []):
                # Clamp seams shifted by the 0.02 overlay inflation back to clean coordinates.
                ef = [round(c + 0.02, 4) if abs((c + 0.02) - round(c + 0.02)) < 0.001 else c for c in elem.get("from", [0, 0, 0])]
                et = [round(c - 0.02, 4) if abs((c - 0.02) - round(c - 0.02)) < 0.001 else c for c in elem.get("to", [16, 16, 16])]
                faces = {}
                for fname in ("north", "east", "south", "west", "up", "down"):
                    if fname in elem.get("faces", {}):
                        tex_key = (
                            "top" if fname == "up" and "top" in merged_textures
                            else "bottom" if fname == "down" and "bottom" in merged_textures
                            else base_tex
                        )
                        face_def = {"texture": f"#{tex_key}"}
                        cull = elem["faces"][fname].get("cullface")
                        if cull:
                            face_def["cullface"] = cull
                        faces[fname] = face_def
                merged_elements.append({"from": ef, "to": et, "faces": faces})
    for elem in overlay_raw.get("elements", []):
        e = json.loads(json.dumps(elem))
        e_from = e.get("from", [0, 0, 0])
        e_to = e.get("to", [16, 16, 16])
        if e_from == [0, 0, 0] and e_to == [16, 16, 16]:
            e["from"] = [-0.02, -0.02, -0.02]
            e["to"] = [16.02, 16.02, 16.02]
        for face in e.get("faces", {}).values():
            tex = face.get("texture")
            if tex in remap:
                face["texture"] = remap[tex]
        merged_elements.append(e)

    out = {
        "parent": "minecraft:block/block",
        "textures": merged_textures,
        "elements": merged_elements,
    }
    if "display" in overlay_raw:
        out["display"] = overlay_raw["display"]
    return out


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    clean_dir(MOD_DIR / "assets")
    clean_dir(MOD_DIR / "data")

    block_specs = build_block_specs()
    counts = {
        "blocks_declared": 0,
        "textures": 0,
        "blockstates": 0,
        "models": 0,
        "models_flattened": 0,
        "item_defs": 0,
        "loot_tables": 0,
        "recipes_vanilla": 0,
        "recipes_cutter": 0,
        "tags_do": 0,
        "tags_mc": 0,
        "advancements": 0,
    }

    with zipfile.ZipFile(JAR_PATH) as z:
        jar_blocks = {
            n.split("/")[-1][:-5]
            for n in z.namelist()
            if n.startswith(f"assets/{NS}/blockstates/") and n.endswith(".json")
        }
        assert jar_blocks == set(block_specs.keys()), (
            f"Block mismatch! missing={jar_blocks - set(block_specs)} extra={set(block_specs) - jar_blocks}"
        )

        # 1. Assets: textures, blockstates, models, lang (skip assets/minecraft overrides).
        non_gui_textures: list[str] = []
        for name in sorted(z.namelist()):
            if name.endswith("/") or not name.startswith(f"assets/{NS}/"):
                continue
            dest = MOD_DIR / name
            if "/textures/" in name:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(z.read(name))
                counts["textures"] += 1
                rel_tex = name.split(f"assets/{NS}/textures/", 1)[1]
                if rel_tex.endswith(".png") and not rel_tex.startswith("gui/"):
                    non_gui_textures.append(f"{NS}:{rel_tex[:-4]}")
            elif "/blockstates/" in name and name.endswith(".json"):
                bs = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(dest, normalize_blockstate_rotations(bs))
                counts["blockstates"] += 1
            elif "/models/" in name and name.endswith(".json"):
                model = json.loads(z.read(name).decode("utf-8"))
                loader = model.get("loader")
                if loader == "neoforge:composite":
                    model = expand_composite_model(z, model)
                    counts["models_flattened"] += 1
                elif loader:
                    model.pop("loader", None)
                # Remove NeoForge-only render_type strings if any
                model.pop("render_type", None)
                # Reparent override-only item models to their default geometry spec model.
                if name in ITEM_OVERRIDE_DEFAULTS:
                    model["parent"] = ITEM_OVERRIDE_DEFAULTS[name]
                cc.write_json(dest, model)
                counts["models"] += 1
            elif name == f"assets/{NS}/lang/en_us.json":
                lang = json.loads(z.read(name).decode("utf-8"))
                lang[f"itemGroup.{NS}.{NS}"] = "Domum Ornamentum"
                for block_id, label in sorted(MISSING_BLOCK_LANG_NAMES.items()):
                    lang.setdefault(f"block.{NS}.{block_id}", label)
                cc.write_json(dest, lang)

        # 1b. Block atlas sources for all non-GUI mod textures.
        if non_gui_textures:
            cc.write_json(
                MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
                {
                    "sources": [
                        {"type": "minecraft:single", "resource": tex}
                        for tex in sorted(set(non_gui_textures))
                    ]
                },
            )

        # 2. Item model definitions for all 100 block items (Horizon 26.4.1 requires assets/<ns>/items/<id>.json).
        for block_id in sorted(block_specs.keys()):
            cc.write_item_definition(MOD_DIR, NS, block_id, f"{NS}:item/{block_id}")
            counts["item_defs"] += 1

        # 3. Horizon block declarations for all 100 blocks.
        for block_id, spec in sorted(block_specs.items()):
            cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)
            counts["blocks_declared"] += 1

        # 4. Creative tab with all 100 items (Architect's Cutter first).
        tab_items = [f"{NS}:architectscutter"] + [
            f"{NS}:{b}" for b in sorted(block_specs.keys()) if b != "architectscutter"
        ]
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
            {
                "title": f"itemGroup.{NS}.{NS}",
                "icon": f"{NS}:architectscutter",
                "items": tab_items,
            },
        )

        # 5. Data: loot tables, recipes, tags, advancements.
        for name in sorted(z.namelist()):
            if name.endswith("/") or not name.endswith(".json"):
                continue

            if name.startswith(f"data/{NS}/loot_table/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                converted = loot_26(raw)
                cc.write_json(MOD_DIR / name, converted)
                counts["loot_tables"] += 1

            elif name.startswith(f"data/{NS}/recipe/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                if raw.get("type") == f"{NS}:architects_cutter":
                    # Store cutter recipes under data/domum_ornamentum/architects_cutter/ so
                    # Horizon's vanilla recipe loader doesn't reject unknown recipe types.
                    out_path = MOD_DIR / f"data/{NS}/architects_cutter/{name.split('/')[-1]}"
                    cc.write_json(out_path, raw)
                    counts["recipes_cutter"] += 1
                else:
                    raw = cc.strip_neoforge_conditions(raw)
                    raw = rewrite_c_strings(raw)
                    raw = flatten_recipe(raw)
                    cc.write_json(MOD_DIR / name, raw)
                    counts["recipes_vanilla"] += 1

            elif name.startswith(f"data/{NS}/tags/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                new_vals = []
                seen = set()
                for entry in raw.get("values", []):
                    val = entry["id"] if isinstance(entry, dict) else entry
                    if val in C_TAG_EXPANSIONS:
                        for rep in C_TAG_EXPANSIONS[val]:
                            if rep not in seen:
                                new_vals.append(rep)
                                seen.add(rep)
                    elif val not in seen:
                        new_vals.append(val)
                        seen.add(val)
                raw["values"] = new_vals
                cc.write_json(MOD_DIR / name, raw)
                counts["tags_do"] += 1

            elif name.startswith("data/minecraft/tags/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                raw.setdefault("replace", False)
                cc.write_json(MOD_DIR / name, raw)
                counts["tags_mc"] += 1

            elif name.startswith(f"data/{NS}/advancement/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                # Skip recipe unlock advancements pointing to cutter recipes (not in vanilla recipe manager).
                rewards = raw.get("rewards", {})
                recipes = rewards.get("recipes", [])
                if any(
                    f"data/{NS}/recipe/{r.split(':', 1)[-1]}.json" in z.namelist()
                    and json.loads(
                        z.read(f"data/{NS}/recipe/{r.split(':', 1)[-1]}.json").decode("utf-8")
                    ).get("type")
                    == f"{NS}:architects_cutter"
                    for r in recipes
                ):
                    continue
                raw = rewrite_c_strings(raw)
                # Horizon MC 26.4.1 uses plural `recipes` on minecraft:recipe_unlocked conditions.
                for crit in raw.get("criteria", {}).values():
                    if isinstance(crit, dict) and crit.get("trigger") == "minecraft:recipe_unlocked":
                        cond = crit.get("conditions")
                        if isinstance(cond, dict) and "recipe" in cond:
                            cond["recipes"] = cond.pop("recipe")
                cc.write_json(MOD_DIR / name, raw)
                counts["advancements"] += 1

    copied_lic = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Bundle NOTICE inside mod/ so cargo-horizon-mod packs attribution into the .hmod.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
    print(f"[PERMISSIVE_EXTRACT] {counts} license_files={copied_lic}")


if __name__ == "__main__":
    main()
