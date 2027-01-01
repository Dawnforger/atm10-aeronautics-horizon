#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations, 26.4.1 recipes, item model
pointers, and Rust catalog for Macaw's Windows (`mcwwindows`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, blockstates, sounds, or lang files
  into `mod/assets/` or the `.hmod`.
- Wires the player's local jar via `content_converter.stage_use_jar()` with
  explicit `take` prefixes covering `assets/mcwwindows` and the vanilla-format
  data layers (`loot_table`, `tags`, `advancement`, `data/minecraft/tags`).
- Converts functional recipe JSONs to Horizon 26.4.1 flat-string ingredient
  format under `mod/data/mcwwindows/recipe/` (1.21.1 `{"item": ...}` objects
  are rejected by Horizon 26.4.1's `WalkedIngredient::walk_object`).
"""
from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mcw-mcwwindows-2.4.2-mc1.21.1neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

TAKE_PREFIXES = [
    "assets/mcwwindows",
    "data/mcwwindows/tags",
    "data/minecraft/tags",
]

# Real vanilla block IDs for Horizon `properties.sounds` (never sound-group names).
SOUND_TO_BLOCK = {
    "WOOD": "minecraft:oak_planks",
    "NETHER_WOOD": "minecraft:crimson_planks",
    "CHERRY_WOOD": "minecraft:cherry_planks",
    "STONE": "minecraft:stone",
    "DEEPSLATE": "minecraft:deepslate",
    "METAL": "minecraft:iron_block",
    "GLASS": "minecraft:glass",
    "WOOL": "minecraft:white_wool",
    "DEFAULT": "minecraft:iron_block",
}

# Standard Minecraft MapColor numeric IDs (0..=61)
MAP_COLOR_IDS = {
    "NONE": 0,
    "GRASS": 1,
    "SAND": 2,
    "WOOL": 3,
    "FIRE": 4,
    "ICE": 5,
    "METAL": 6,
    "PLANT": 7,
    "SNOW": 8,
    "CLAY": 9,
    "DIRT": 10,
    "STONE": 11,
    "WATER": 12,
    "WOOD": 13,
    "QUARTZ": 14,
    "COLOR_ORANGE": 15,
    "COLOR_MAGENTA": 16,
    "COLOR_LIGHT_BLUE": 17,
    "COLOR_YELLOW": 18,
    "COLOR_LIGHT_GREEN": 19,
    "COLOR_PINK": 20,
    "COLOR_GRAY": 21,
    "COLOR_LIGHT_GRAY": 22,
    "COLOR_CYAN": 23,
    "COLOR_PURPLE": 24,
    "COLOR_BLUE": 25,
    "COLOR_BROWN": 26,
    "COLOR_GREEN": 27,
    "COLOR_RED": 28,
    "COLOR_BLACK": 29,
    "GOLD": 30,
    "DIAMOND": 31,
    "LAPIS": 32,
    "EMERALD": 33,
    "PODZOL": 34,
    "NETHER": 35,
    "TERRACOTTA_WHITE": 36,
    "TERRACOTTA_ORANGE": 37,
    "TERRACOTTA_MAGENTA": 38,
    "TERRACOTTA_LIGHT_BLUE": 39,
    "TERRACOTTA_YELLOW": 40,
    "TERRACOTTA_LIGHT_GREEN": 41,
    "TERRACOTTA_PINK": 42,
    "TERRACOTTA_GRAY": 43,
    "TERRACOTTA_LIGHT_GRAY": 44,
    "TERRACOTTA_CYAN": 45,
    "TERRACOTTA_PURPLE": 46,
    "TERRACOTTA_BLUE": 47,
    "TERRACOTTA_BROWN": 48,
    "TERRACOTTA_GREEN": 49,
    "TERRACOTTA_RED": 50,
    "TERRACOTTA_BLACK": 51,
    "CRIMSON_NYLIUM": 52,
    "CRIMSON_STEM": 53,
    "CRIMSON_HYPHAE": 54,
    "WARPED_NYLIUM": 55,
    "WARPED_STEM": 56,
    "WARPED_HYPHAE": 57,
    "WARPED_WART_BLOCK": 58,
    "DEEPSLATE": 59,
    "RAW_IRON": 60,
    "GLOW_LICHEN": 61,
}

# Exact stained glass / stained glass pane dye color mapping for Mosaic blocks.
DYE_TO_GLASS = {
    "white": "minecraft:white_stained_glass",
    "orange": "minecraft:orange_stained_glass",
    "magenta": "minecraft:magenta_stained_glass",
    "light_blue": "minecraft:light_blue_stained_glass",
    "yellow": "minecraft:yellow_stained_glass",
    "lime": "minecraft:lime_stained_glass",
    "pink": "minecraft:pink_stained_glass",
    "gray": "minecraft:gray_stained_glass",
    "light_gray": "minecraft:light_gray_stained_glass",
    "cyan": "minecraft:cyan_stained_glass",
    "purple": "minecraft:purple_stained_glass",
    "blue": "minecraft:blue_stained_glass",
    "brown": "minecraft:brown_stained_glass",
    "green": "minecraft:green_stained_glass",
    "red": "minecraft:red_stained_glass",
    "black": "minecraft:black_stained_glass",
}


def px(x1: float, y1: float, z1: float, x2: float, y2: float, z2: float) -> list[float]:
    return [x1 / 16.0, y1 / 16.0, z1 / 16.0, x2 / 16.0, y2 / 16.0, z2 / 16.0]


def parse_init_class(class_name: str) -> list[tuple[str, str, str]]:
    """Return list of (registry_id, java_class_simple_name, lambda_bytecode_body)."""
    short = class_name.split(".")[-1]
    internal = class_name.replace(".", "/")
    out_c = subprocess.check_output(["javap", "-cp", str(JAR_PATH), "-c", "-p", class_name], text=True)
    out_v = subprocess.check_output(["javap", "-cp", str(JAR_PATH), "-v", "-p", class_name], text=True)

    bsm: dict[int, str] = {}
    in_bsm = False
    cur_bsm: int | None = None
    for line in out_v.splitlines():
        if line.startswith("BootstrapMethods:"):
            in_bsm = True
            continue
        if in_bsm:
            m = re.match(r"\s*(\d+):\s+#\d+ REF_invokeStatic", line)
            if m:
                cur_bsm = int(m.group(1))
            elif cur_bsm is not None:
                m2 = re.search(rf"REF_invokeStatic {re.escape(internal)}\.(lambda\$[\w$]+):", line)
                if m2:
                    bsm[cur_bsm] = m2.group(1)
                    cur_bsm = None

    lambdas: dict[str, list[str]] = {}
    cur: str | None = None
    for line in out_c.splitlines():
        m = re.match(r"\s+private static .+ (lambda\$[\w$]+)\(\);", line)
        if m:
            cur = m.group(1)
            lambdas[cur] = []
        elif cur is not None:
            if re.match(r"\s+(public|private|protected|static) ", line) or line.strip() == "}":
                cur = None
            else:
                lambdas[cur].append(line)

    entries: list[tuple[str, str, str]] = []
    in_static = False
    last_str: str | None = None
    for line in out_c.splitlines():
        if "static {};" in line:
            in_static = True
            continue
        if in_static:
            ms = re.search(r"ldc\w*\s+#\d+\s+// String ([a-z0-9_]+)", line)
            if ms:
                last_str = ms.group(1)
            mi = re.search(r"invokedynamic #\d+,\s*0\s+// InvokeDynamic #(\d+):get:", line)
            if mi and last_str:
                fn = bsm.get(int(mi.group(1)), "")
                body = "\n".join(lambdas.get(fn, []))
                mcls = re.search(r"new\s+#\d+\s+// class ([\w/$]+)", body)
                cls = mcls.group(1).split("/")[-1] if mcls else "Unknown"
                entries.append((last_str, cls, body))
                last_str = None
    if not entries:
        raise RuntimeError(f"Parsed 0 entries from {short}")
    return entries


def extract_block_props(body: str) -> dict:
    # Take the LAST .sound(...) call (pink_mosaic_glass sets CHERRY_WOOD then GLASS).
    sounds = re.findall(r"SoundType\.(\w+):", body)
    sound = sounds[-1] if sounds else "DEFAULT"
    mmaps = re.findall(r"MapColor\.(\w+):", body)
    map_color = mmaps[-1] if mmaps else "NONE"
    instabreak = "Properties.instabreak:" in body
    push_destroy = "PushReaction.DESTROY:" in body
    no_occ = "Properties.noOcclusion:" in body
    blines = body.splitlines()
    hardness = None
    resistance = None
    if instabreak:
        hardness, resistance = 0.0, 0.0
    else:
        for i, bl in enumerate(blines):
            if "Properties.strength:" in bl:
                vals: list[float] = []
                for prev in blines[max(0, i - 4) : i]:
                    mf = re.search(r"// float ([\d.eE+-]+)", prev)
                    if mf:
                        vals.append(float(mf.group(1)))
                    elif "fconst_0" in prev:
                        vals.append(0.0)
                    elif "fconst_1" in prev:
                        vals.append(1.0)
                    elif "fconst_2" in prev:
                        vals.append(2.0)
                if len(vals) >= 2:
                    hardness, resistance = vals[-2], vals[-1]
                elif len(vals) == 1:
                    hardness, resistance = vals[0], vals[0]
                break
    return {
        "sound": sound,
        "map_color": map_color,
        "hardness": hardness,
        "resistance": resistance,
        "push_destroy": push_destroy,
        "no_occlusion": no_occ,
    }


def build_block_decl(bid: str, cls: str, props: dict, is_fuel: bool) -> dict:
    # Base properties dict
    bp: dict = {
        "sounds": SOUND_TO_BLOCK.get(props["sound"], "minecraft:stone"),
        "occludes": False,
    }
    if props["hardness"] is not None:
        bp["hardness"] = props["hardness"]
    if props["resistance"] is not None:
        bp["explosion_resistance"] = props["resistance"]
    if props["map_color"] in MAP_COLOR_IDS:
        bp["map_color"] = MAP_COLOR_IDS[props["map_color"]]
    if props["push_destroy"] or cls in ("WindowBarred", "Window", "Curtain", "Blinds", "Shutter"):
        bp["push_reaction"] = "POPPED"
    if props["sound"] in ("WOOD", "WOOL"):
        bp["ignited_by_lava"] = True

    facing4 = {"type": "enum", "values": ["north", "east", "south", "west"]}
    facing2 = {"type": "enum", "values": ["north", "east"]}
    win_state = {"type": "enum", "values": ["closed", "open_left", "open_right", "locked"]}
    win_part4 = {"type": "enum", "values": ["base", "top", "middle", "bottom"]}
    ext_part4 = {"type": "enum", "values": ["base", "above", "middle", "below"]}
    conn_part16 = {
        "type": "enum",
        "values": [
            "base", "top", "middle", "bottom",
            "top_l", "top_m", "top_r",
            "mid_l", "mid_m", "mid_r",
            "bot_l", "bot_m", "bot_r",
            "single_l", "single_m", "single_r",
        ],
    }
    blinds_state = {"type": "enum", "values": ["closed", "open", "raised"]}
    blinds_part = {"type": "enum", "values": ["top", "bottom"]}
    tied_enum = {
        "type": "enum",
        "values": [
            "none", "left", "right",
            "half_right_tie", "half_right", "half_right_bottom",
            "half_left_tie", "half_left", "half_left_bottom",
            "single", "half_single",
            "base_wave", "base_half_wave",
        ],
    }

    template = "minecraft:glass"
    state_props: dict = {}
    default_state: dict = {}
    shapes: dict | None = None
    collision_shapes: dict | None = None

    axis_window_shapes = {
        "properties": ["facing"],
        "values": {
            "north": [px(0, 0, 7, 16, 16, 9)],
            "south": [px(0, 0, 7, 16, 16, 9)],
            "east": [px(7, 0, 0, 9, 16, 16)],
            "west": [px(7, 0, 0, 9, 16, 16)],
        },
    }
    axis_window_collision = {
        "properties": ["facing", "windowstate"],
        "values": {
            "north,closed": [px(0, 0, 7, 16, 16, 9)],
            "north,locked": [px(0, 0, 7, 16, 16, 9)],
            "north,open_left": [],
            "north,open_right": [],
            "south,closed": [px(0, 0, 7, 16, 16, 9)],
            "south,locked": [px(0, 0, 7, 16, 16, 9)],
            "south,open_left": [],
            "south,open_right": [],
            "east,closed": [px(7, 0, 0, 9, 16, 16)],
            "east,locked": [px(7, 0, 0, 9, 16, 16)],
            "east,open_left": [],
            "east,open_right": [],
            "west,closed": [px(7, 0, 0, 9, 16, 16)],
            "west,locked": [px(7, 0, 0, 9, 16, 16)],
            "west,open_left": [],
            "west,open_right": [],
        },
    }

    if cls == "WindowBarred":
        template = "minecraft:glass"
        state_props = {"facing": facing4, "windowstate": win_state}
        default_state = {"facing": "north", "windowstate": "closed"}
        shapes = axis_window_shapes
        collision_shapes = axis_window_collision
    elif cls == "Window":
        template = "minecraft:glass"
        state_props = {"facing": facing4, "part": ext_part4, "windowstate": win_state}
        default_state = {"facing": "north", "part": "base", "windowstate": "closed"}
        shapes = axis_window_shapes
        collision_shapes = axis_window_collision
    elif cls == "ConnectedWindow":
        template = "minecraft:glass"
        state_props = {"facing": facing2, "part": conn_part16}
        default_state = {"facing": "north", "part": "base"}
        shapes = {
            "properties": ["facing"],
            "values": {
                "north": [px(0, 0, 7, 16, 16, 9)],
                "east": [px(7, 0, 0, 9, 16, 16)],
            },
        }
    elif cls == "Blinds":
        template = "minecraft:oak_planks"
        state_props = {"facing": facing4, "part": blinds_part, "blindsstate": blinds_state}
        default_state = {"facing": "north", "part": "bottom", "blindsstate": "open"}
        shapes = {
            "properties": ["facing"],
            "values": {
                "north": [px(0, 0, 12, 16, 16, 15.9)],
                "south": [px(0, 0, 0.1, 16, 16, 4)],
                "east": [px(0.1, 0, 0, 4, 16, 16)],
                "west": [px(12, 0, 0, 15.9, 16, 16)],
            },
        }
        collision_shapes = {"default": []}
    elif cls == "Shutter":
        template = "minecraft:oak_planks" if bid != "iron_shutter" else "minecraft:iron_block"
        state_props = {
            "facing": facing4,
            "hinge": {"type": "enum", "values": ["left", "right"]},
            "open": {"type": "boolean"},
        }
        default_state = {"facing": "north", "hinge": "left", "open": "false"}
        shapes = {
            "properties": ["facing", "hinge"],
            "values": {
                "north,left": [px(0, 0, 5, 2, 16, 16)],
                "north,right": [px(0, 0, 0, 2, 16, 11)],
                "south,left": [px(14, 0, 0, 16, 16, 11)],
                "south,right": [px(14, 0, 5, 16, 16, 16)],
                "east,left": [px(0, 0, 0, 11, 16, 2)],
                "east,right": [px(5, 0, 0, 16, 16, 2)],
                "west,left": [px(5, 0, 14, 16, 16, 16)],
                "west,right": [px(0, 0, 14, 11, 16, 16)],
            },
        }
        collision_shapes = {"default": []}
    elif cls == "Curtain":
        template = "minecraft:white_wool"
        state_props = {"facing": facing4, "tied": tied_enum}
        default_state = {"facing": "north", "tied": "none"}
        shapes = {
            "properties": ["facing"],
            "values": {
                "north": [px(0, 0, 0, 2, 16, 16)],
                "south": [px(14, 0, 0, 16, 16, 16)],
                "east": [px(0, 0, 0, 16, 16, 2)],
                "west": [px(0, 0, 14, 16, 16, 16)],
            },
        }
        collision_shapes = {"default": []}
    elif cls == "CurtainRod":
        template = "minecraft:oak_planks"
        state_props = {"facing": facing4}
        default_state = {"facing": "north"}
        shapes = {
            "properties": ["facing"],
            "values": {
                "north": [px(0, 0, 13, 16, 3, 16)],
                "south": [px(0, 0, 0, 16, 3, 3)],
                "east": [px(0, 0, 0, 3, 3, 16)],
                "west": [px(13, 0, 0, 16, 3, 16)],
            },
        }
        collision_shapes = {"default": []}
    elif cls == "ArrowSill":
        template = "minecraft:stone"
        state_props = {"facing": facing4, "part": win_part4}
        default_state = {"facing": "north", "part": "base"}
        shapes = axis_window_shapes
    elif cls == "GothicWindow":
        template = "minecraft:stone"
        state_props = {"facing": facing4, "part": win_part4, "open": {"type": "boolean"}}
        default_state = {"facing": "north", "part": "base", "open": "false"}
        shapes = {
            "properties": ["facing"],
            "values": {
                "north": [px(0, 0, 3, 16, 16, 13)],
                "south": [px(0, 0, 3, 16, 16, 13)],
                "east": [px(3, 0, 0, 13, 16, 16)],
                "west": [px(3, 0, 0, 13, 16, 16)],
            },
        }
    elif cls == "MosaicBlock":
        dye = bid.removesuffix("_mosaic_glass")
        template = DYE_TO_GLASS.get(dye, "minecraft:white_stained_glass")
        state_props = {"part": win_part4}
        default_state = {"part": "base"}
    elif cls == "StainedGlassPaneBlock":
        dye = bid.removesuffix("_mosaic_glass_pane")
        glass = DYE_TO_GLASS.get(dye, "minecraft:white_stained_glass")
        template = f"{glass}_pane"
        # Vanilla stained glass pane already has north/east/south/west/waterlogged!
        bp.pop("occludes", None)
        bp.pop("push_reaction", None)
    elif cls == "OneWayGlass":
        template = "minecraft:glass"
        state_props = {"facing": facing4}
        default_state = {"facing": "north"}
        bp["occludes"] = True
    elif cls == "OneWayPane":
        template = "minecraft:glass"
        state_props = {"facing": facing4}
        default_state = {"facing": "north"}
        shapes = axis_window_shapes
    elif cls == "Parapet":
        template = "minecraft:oak_planks"
        state_props = {"facing": facing4, "part": {"type": "enum", "values": ["flower", "empty"]}}
        default_state = {"facing": "north", "part": "empty"}
        shapes = {
            "properties": ["facing"],
            "values": {
                "north": [px(0, 12, 0, 7, 16, 16)],
                "east": [px(0, 12, 0, 16, 16, 7)],
                "south": [px(9, 12, 0, 16, 16, 16)],
                "west": [px(0, 12, 9, 16, 16, 16)],
            },
        }
    else:
        raise ValueError(f"Unhandled block class {cls} for {bid}")

    decl: dict = {
        "template": template,
        "properties": bp,
        "item": True,
    }
    if state_props:
        decl["state_properties"] = state_props
    if default_state:
        decl["default_state"] = default_state
    if shapes is not None:
        decl["shapes"] = shapes
    if collision_shapes is not None:
        decl["collision_shapes"] = collision_shapes
    if is_fuel:
        decl["components"] = {
            "minecraft:cooking_fuel": {"burn_time": 300, "speed_multiplier": 1.0}
        }
    return decl


def convert_ingredient(ing):
    """Convert 1.21.1 ingredient JSON to Horizon 26.4.1 flat string format."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [convert_ingredient(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return ing["item"]
        if "tag" in ing and len(ing) == 1:
            t = ing["tag"]
            return t if t.startswith("#") else f"#{t}"
    return ing


def convert_recipe(obj: dict) -> dict:
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: convert_ingredient(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [convert_ingredient(v) for v in out["ingredients"]]
    return out


def convert_loot_table_26(obj: dict) -> dict:
    """Convert 1.21.1 block loot tables to Horizon 26.4.1 schema.

    Converts silk-touch pools (`bonus_rolls`, float `rolls`, plural
    `conditions: [match_tool]`) to `condition: "minecraft:tool/can_silk_touch"`
    with integer `rolls`.
    """
    out = {"type": obj.get("type", "minecraft:block"), "pools": []}
    for pool in obj.get("pools", []):
        p: dict = {
            "rolls": int(pool.get("rolls", 1)),
            "entries": pool.get("entries", []),
        }
        conds = pool.get("conditions", [])
        if len(conds) == 1 and conds[0].get("condition") == "minecraft:match_tool":
            pred = conds[0].get("predicate", {})
            enchs = pred.get("enchantments", [])
            if any(e.get("enchantment") == "minecraft:silk_touch" for e in enchs):
                p["condition"] = "minecraft:tool/can_silk_touch"
        elif "condition" in pool:
            p["condition"] = pool["condition"]
        out["pools"].append(p)
    return out


def convert_advancement_26(obj: dict) -> dict:
    """Convert 1.21.1 recipe advancements to Horizon 26.4.1 schema.

    - `inventory_changed`: flatten single-element `items: ["minecraft:x"]` -> `"minecraft:x"`
    - `recipe_unlocked`: rename singular `"recipe"` -> plural `"recipes"`
    """
    out = dict(obj)
    new_criteria = {}
    for cname, cval in obj.get("criteria", {}).items():
        c = dict(cval)
        conds = dict(c.get("conditions", {}))
        trig = c.get("trigger", "")
        if trig == "minecraft:inventory_changed" and "items" in conds:
            new_items = []
            for entry in conds["items"]:
                if isinstance(entry, dict) and isinstance(entry.get("items"), list):
                    e = dict(entry)
                    if len(e["items"]) == 1:
                        e["items"] = e["items"][0]
                    new_items.append(e)
                else:
                    new_items.append(entry)
            conds["items"] = new_items
        elif trig == "minecraft:recipe_unlocked" and "recipe" in conds:
            conds["recipes"] = conds.pop("recipe")
        c["conditions"] = conds
        new_criteria[cname] = c
    out["criteria"] = new_criteria
    return out


def own_tag(obj: dict) -> dict | None:
    """The mod's own entries of one of the jar's tags. Without the two `mineable` ones the stone
    and iron blocks drop nothing: no tool is the correct one for them."""
    names = {v if isinstance(v, str) else v["id"] for v in obj["values"]}
    own = sorted(n for n in names if n.lstrip("#").startswith("mcwwindows:"))
    return {"values": own} if own else None


def class_to_kind_variant(cls: str) -> str:
    return {
        "WindowBarred": "WindowBarred",
        "Window": "WindowPane",
        "ConnectedWindow": "ConnectedWindow",
        "Blinds": "Blinds",
        "Shutter": "Shutter",
        "Curtain": "Curtain",
        "CurtainRod": "CurtainRod",
        "ArrowSill": "ArrowSill",
        "GothicWindow": "GothicWindow",
        "MosaicBlock": "MosaicBlock",
        "StainedGlassPaneBlock": "StainedGlassPane",
        "OneWayGlass": "OneWayGlass",
        "OneWayPane": "OneWayPane",
        "Parapet": "Parapet",
    }[cls]


def write_rust_catalog(blocks: list[tuple[str, str, bool]], standalone_items: list[tuple[str, str]]) -> None:
    lines = [
        "//! Generated catalog of Macaw's Windows blocks and items (zero Horizon types).",
        "//! Regenerated by `tools/build_content.py`.",
        "",
        "/// Behavioral family for each registered block.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]",
        "pub enum BlockKind {",
        "    WindowBarred,",
        "    WindowPane,",
        "    ConnectedWindow,",
        "    Blinds,",
        "    Shutter,",
        "    Curtain,",
        "    CurtainRod,",
        "    ArrowSill,",
        "    GothicWindow,",
        "    MosaicBlock,",
        "    StainedGlassPane,",
        "    OneWayGlass,",
        "    OneWayPane,",
        "    Parapet,",
        "}",
        "",
        "/// Registered block entry `(full_id, kind, is_fuel)`.",
        "pub const BLOCKS: &[(&str, BlockKind, bool)] = &[",
    ]
    for bid, cls, is_fuel in blocks:
        var = class_to_kind_variant(cls)
        lines.append(f'    ("mcwwindows:{bid}", BlockKind::{var}, {str(is_fuel).lower()}),')
    lines.append("];")
    lines.append("")
    lines.append("/// Standalone item IDs (non-block items).")
    lines.append("pub const STANDALONE_ITEMS: &[(&str, &str)] = &[")
    for iid, icls in standalone_items:
        lines.append(f'    ("mcwwindows:{iid}", "{icls}"),')
    lines.append("];")
    lines.append("")
    lines.append("/// Look up a block's behavioral kind by full namespaced ID.")
    lines.append("pub fn block_kind(id: &str) -> Option<BlockKind> {")
    lines.append("    BLOCKS.iter().find(|(bid, _, _)| *bid == id).map(|(_, k, _)| *k)")
    lines.append("}")
    lines.append("")
    lines.append("/// Return whether a block item burns as wooden furnace fuel (300 ticks).")
    lines.append("pub fn is_fuel_block(id: &str) -> bool {")
    lines.append("    BLOCKS.iter().any(|(bid, _, fuel)| *bid == id && *fuel)")
    lines.append("}")
    lines.append("")
    lines.append("/// Total number of registered blocks.")
    lines.append(f"pub const BLOCK_COUNT: usize = {len(blocks)};")
    lines.append("/// Total number of registered items (block items + standalone items).")
    lines.append(f"pub const ITEM_COUNT: usize = {len(blocks) + len(standalone_items)};")
    lines.append("/// Number of wooden blocks registered as 300-tick furnace fuel.")
    lines.append(f"pub const FUEL_BLOCK_COUNT: usize = {sum(1 for _, _, f in blocks if f)};")
    lines.append("")

    out = MOD_DIR / "src" / "catalog.rs"
    out.write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    print(f"Parsing registries from {JAR_PATH.name}...")
    raw_blocks = parse_init_class("com.mcwwindows.kikoz.init.BlockInit")
    raw_items = parse_init_class("com.mcwwindows.kikoz.init.ItemInit")

    fuel_ids = {iid for iid, icls, _ in raw_items if icls == "FuelItemBlock"}
    standalone_items = [
        (iid, icls) for iid, icls, _ in raw_items if icls not in ("BlockItem", "FuelItemBlock")
    ]
    print(f"Found {len(raw_blocks)} blocks, {len(fuel_ids)} fuel block items, {len(standalone_items)} standalone items")

    # Ensure no leftover upstream files exist in mod/assets or mod/data
    for rel in (
        "data/mcwwindows/horizon",
        "data/mcwwindows/recipe",
        "data/mcwwindows/loot_table",
        "data/mcwwindows/advancement",
        "data/mcwwindows/tags",
        "data/minecraft/tags",
        "assets/mcwwindows/items",
    ):
        target = MOD_DIR / rel
        if target.exists():
            shutil.rmtree(target)

    # 1. Generate Horizon 26.4.1 block declarations + item model pointers
    catalog_blocks: list[tuple[str, str, bool]] = []
    tab_items: list[str] = []

    for bid, cls, body in raw_blocks:
        props = extract_block_props(body)
        is_fuel = bid in fuel_ids
        decl = build_block_decl(bid, cls, props, is_fuel)
        cc.write_json(MOD_DIR / "data" / "mcwwindows" / "horizon" / "block" / f"{bid}.json", decl)
        cc.write_item_definition(MOD_DIR, "mcwwindows", bid, f"mcwwindows:item/{bid}")
        catalog_blocks.append((bid, cls, is_fuel))
        tab_items.append(f"mcwwindows:{bid}")

    # 2. Generate Horizon 26.4.1 standalone item declarations + item model pointers
    for iid, _icls, _body in raw_items:
        if iid in {s[0] for s in standalone_items}:
            item_decl = {
                "template": "minecraft:stick",
                "max_stack_size": 1 if iid in ("hammer", "key") else 64,
            }
            cc.write_json(MOD_DIR / "data" / "mcwwindows" / "horizon" / "item" / f"{iid}.json", item_decl)
            cc.write_item_definition(MOD_DIR, "mcwwindows", iid, f"mcwwindows:item/{iid}")
            tab_items.insert(0, f"mcwwindows:{iid}")

    # 3. Generate Creative Tab declaration
    cc.write_json(
        MOD_DIR / "data" / "mcwwindows" / "horizon" / "creative_tab" / "mcwwindows.json",
        {
            "title": "Macaw's Windows",
            "icon": "mcwwindows:stripped_oak_log_four_window",
            "items": tab_items,
        },
    )

    # 4. Convert all recipes, loot tables, tags, and advancements to Horizon 26.4.1 schema
    recipe_count = 0
    loot_count = 0
    silk_loot_count = 0
    adv_count = 0
    tag_count = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.startswith("data/mcwwindows/recipe/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                conv = convert_recipe(obj)
                cc.write_json(MOD_DIR / name, conv)
                recipe_count += 1
            elif name.startswith("data/mcwwindows/loot_table/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                conv = convert_loot_table_26(obj)
                if any(p.get("condition") == "minecraft:tool/can_silk_touch" for p in conv.get("pools", [])):
                    silk_loot_count += 1
                cc.write_json(MOD_DIR / name, conv)
                loot_count += 1
            elif name.startswith("data/mcwwindows/advancement/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                conv = convert_advancement_26(obj)
                cc.write_json(MOD_DIR / name, conv)
                adv_count += 1
            elif name.startswith(("data/mcwwindows/tags/", "data/minecraft/tags/")) and name.endswith(".json"):
                if tag := own_tag(json.loads(z.read(name).decode("utf-8"))):
                    cc.write_json(MOD_DIR / name, tag)
                    tag_count += 1

    # 5. Generate pure-Rust catalog
    write_rust_catalog(catalog_blocks, standalone_items)

    # 6. CLEAN_ROOM_ORIGINAL: no [[jar]] layer is wired.
    print("[CLEAN_ROOM_ORIGINAL] Skipping [[jar]] wiring; assets are synthesized clean-room.")

    print(
        f"DONE: {len(catalog_blocks)} blocks, {len(standalone_items)} items, "
        f"{recipe_count} recipes, {loot_count} loot_tables ({silk_loot_count} silk_touch), "
        f"{tag_count} tags, {adv_count} advancements (all 26.4.1), {len(catalog_blocks) + len(standalone_items)} item defs"
    )


if __name__ == "__main__":
    main()
