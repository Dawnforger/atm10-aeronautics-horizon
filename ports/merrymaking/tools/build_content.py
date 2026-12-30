#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content declarations for Mama's MerryMaking.

Asset policy: ARR_USE_JAR
- ZERO upstream textures, models, sounds, lang, geo, animations, or patchouli files are copied
  into mod/assets/ or the .hmod.
- Client assets are wired passively via [[jar]] in mod/horizon-mod.toml (`take = ["assets/merrymaking"]`).
- mod/assets/merrymaking/items/<id>.json contains only 1-line clean-room Horizon 26.4.1 item model
  pointer JSONs referencing `merrymaking:item/<id>` from the player's local jar.
- mod/data/merrymaking/horizon/{block,item,entity_type,creative_tab}/*.json are clean-room
  Horizon 26.4.1 registry declarations generated from MMBlocks/MMItems metadata.
- Recipes, loot tables (converted to 26.4.1 match_block / condition / modifier format), worldgen
  features, jukebox songs, and minecraft tags are normalized for Horizon 26.4.1, skipping the
  11 recipes and 1 loot table referencing absent optional mods (happyhallows, herbsandharvest, patchouli).
"""
from __future__ import annotations

import json
import re
import shutil
import struct
import subprocess
import sys
import zipfile
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/merrymaking-1.21.1-17.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"
NS = "merrymaking"

ABSENT_MOD_NAMESPACES = {"happyhallows", "herbsandharvest", "patchouli"}
HORIZ_FACINGS = ["north", "south", "east", "west"]

# Real vanilla block IDs allowed for `properties.sounds` (never sound-group names!).
WOOD_SOUND = "minecraft:oak_planks"
STONE_SOUND = "minecraft:stone"
BRICK_SOUND = "minecraft:stone_bricks"
LEAVES_SOUND = "minecraft:spruce_leaves"
WOOL_SOUND = "minecraft:white_wool"
GLASS_SOUND = "minecraft:glass"
METAL_SOUND = "minecraft:iron_block"
GRASS_SOUND = "minecraft:grass_block"
CAKE_SOUND = "minecraft:white_wool"

# Standalone item -> vanilla template mapping matching MMItems bytecode
FOOD_TEMPLATES = {
    "ham": "minecraft:porkchop",
    "cooked_ham": "minecraft:cooked_porkchop",
    "rugelach": "minecraft:bread",
    "latke": "minecraft:bread",
    "tree_christmas_cookie": "minecraft:cookie",
    "stocking_christmas_cookie": "minecraft:cookie",
    "mitten_christmas_cookie": "minecraft:cookie",
    "candy_cane": "minecraft:cookie",
    "gingerbread_dough": "minecraft:cookie",
    "cookie_dough": "minecraft:cookie",
    "gingerbread_cookie": "minecraft:cookie",
    "fudge": "minecraft:cookie",
    "icing": "minecraft:cookie",
    "mug_cocoa": "minecraft:rotten_flesh",
    "hot_cocoa": "minecraft:beetroot_soup",
    "egg_nog": "minecraft:beetroot_soup",
    "peppermint_cocoa": "minecraft:beetroot_soup",
    "dried_sweet_berries": "minecraft:apple",
    "bottle_of_mint": "minecraft:honey_bottle",
}

GARLAND_DECO_TYPES = [
    "empty",
    "garland",
    "garland_white",
    "garland_multi",
    "garland_web",
    "garland_skull",
    "garland_pumpkin",
    "garland_bat",
]

LIGHTS_CONN_TYPES = [
    "default",
    "left_corner",
    "left_corner_inverted",
    "right_corner",
    "right_corner_inverted",
]


def extract_registered_ids(class_name: str) -> list[str]:
    out = subprocess.check_output(
        ["javap", "-cp", str(JAR_PATH), "-c", "-p", class_name], text=True
    )
    clinit = out[out.index("static {};"):]
    seen: list[str] = []
    seen_set: set[str] = set()
    for m in re.finditer(r"// String ([a-z0-9_]+)", clinit):
        name = m.group(1)
        if name == NS or name in seen_set:
            continue
        seen_set.add(name)
        seen.append(name)
    return seen


def is_stone_name(name: str) -> bool:
    return any(
        k in name
        for k in (
            "stone",
            "deepslate",
            "blackstone",
            "granite",
            "diorite",
            "andesite",
            "brick",
            "prismarine",
            "quartz",
            "cobble",
        )
    )


def bool_prop() -> dict:
    return {"type": "boolean"}


def enum_prop(values: list[str]) -> dict:
    return {"type": "enum", "values": values}


def block_decl(name: str, bs_props: dict[str, list[str]]) -> dict:
    """Build a clean-room Horizon 26.4.1 `horizon/block/<name>.json` declaration."""
    # 1. Stairs (28 blocks)
    if name.endswith("_stairs"):
        stone = is_stone_name(name)
        return {
            "template": "minecraft:stone_brick_stairs" if stone else "minecraft:oak_stairs",
            "item": True,
            "properties": {
                "hardness": 1.5 if stone else 0.5,
                "explosion_resistance": 6.0 if stone else 2.0,
                "sounds": BRICK_SOUND if stone else WOOD_SOUND,
                "random_ticks": name.startswith("roof_"),
            },
        }

    # 2. Slabs (28 blocks)
    if name.endswith("_slab"):
        stone = is_stone_name(name)
        return {
            "template": "minecraft:stone_brick_slab" if stone else "minecraft:oak_slab",
            "item": True,
            "properties": {
                "hardness": 1.5 if stone else 0.5,
                "explosion_resistance": 6.0 if stone else 2.0,
                "sounds": BRICK_SOUND if stone else WOOD_SOUND,
            },
        }

    # 3. Doors (36 blocks)
    if name.endswith("_door"):
        return {
            "template": "minecraft:oak_door",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "sounds": WOOD_SOUND,
                "occludes": False,
            },
        }

    # 4. Fence gates (44 blocks)
    if name.endswith("_fence_gate"):
        return {
            "template": "minecraft:oak_fence_gate",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 3.0,
                "sounds": WOOD_SOUND,
                "occludes": False,
            },
        }

    # 5. Fences (44 blocks)
    if name.endswith("_fence"):
        return {
            "template": "minecraft:oak_fence",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 3.0,
                "sounds": WOOD_SOUND,
                "occludes": False,
            },
        }

    # 6. Walls (60 blocks)
    if name.endswith("_wall"):
        return {
            "template": "minecraft:cobblestone_wall",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 6.0,
                "sounds": STONE_SOUND,
                "occludes": False,
            },
        }

    # 7. Leaves (5 blocks)
    if name.startswith("spruce_leaves_"):
        decl = {
            "template": "minecraft:spruce_leaves",
            "item": True,
            "properties": {
                "hardness": 0.2,
                "sounds": LEAVES_SOUND,
                "occludes": False,
            },
        }
        if "lights" in name:
            decl["properties"]["light"] = 7
        return decl

    # 8. Plants
    if name == "holly_sapling":
        return {
            "template": "minecraft:spruce_sapling",
            "item": True,
            "properties": {"hardness": 0.0, "sounds": GRASS_SOUND, "occludes": False},
        }

    if name == "tiny_spruce":
        return {
            "template": "minecraft:fern",
            "item": True,
            "properties": {
                "hardness": 0.5,
                "sounds": GRASS_SOUND,
                "occludes": False,
                "random_ticks": True,
            },
        }

    # 9. Mantels (15 blocks)
    if name.endswith("_mantel"):
        stone = is_stone_name(name)
        return {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 1.5 if stone else 1.0,
                "explosion_resistance": 6.0 if stone else 2.0,
                "sounds": STONE_SOUND if stone else WOOD_SOUND,
                "occludes": False,
            },
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "section": enum_prop(["0", "1", "2", "3", "4"]),
                "corner": bool_prop(),
                "stocking": bool_prop(),
                "lit": bool_prop(),
                "type": enum_prop(GARLAND_DECO_TYPES),
            },
            "default_state": {
                "facing": "north",
                "section": "0",
                "corner": "false",
                "stocking": "false",
                "lit": "false",
                "type": "empty",
            },
        }

    # 10. Christmas trees (2 blocks with ChristmasTreeBlockEntity!)
    if name in ("christmas_tree_spruce", "christmas_tree_snowy"):
        return {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 0.5,
                "sounds": LEAVES_SOUND,
                "occludes": False,
            },
            "state_properties": {
                "deco": enum_prop(["0", "1", "2", "3"]),
                "garland": bool_prop(),
                "lights": enum_prop(["0", "1", "2", "3"]),
                "lit": bool_prop(),
                "section": enum_prop(["0", "1", "2"]),
            },
            "default_state": {
                "deco": "0",
                "garland": "false",
                "lights": "0",
                "lit": "false",
                "section": "0",
            },
        }

    # 11. Fireplace logs
    if name == "fireplace_logs":
        return {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {
                "hardness": 1.0,
                "sounds": WOOD_SOUND,
                "occludes": False,
            },
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "lit": bool_prop(),
                "burned": bool_prop(),
            },
            "default_state": {"facing": "north", "lit": "false", "burned": "false"},
        }

    # 12. Lamp post
    if name == "lamp_post":
        return {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 6.0,
                "sounds": METAL_SOUND,
                "occludes": False,
            },
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "lit": bool_prop(),
                "up": bool_prop(),
                "down": bool_prop(),
                "both": bool_prop(),
                "deco": enum_prop(["0", "1", "2", "3", "4"]),
            },
            "default_state": {
                "facing": "north",
                "lit": "false",
                "up": "false",
                "down": "false",
                "both": "false",
                "deco": "0",
            },
        }

    # 13. Topper
    if name == "topper":
        return {
            "template": "minecraft:glass",
            "item": True,
            "properties": {"hardness": 0.2, "sounds": GLASS_SOUND, "occludes": False, "light": 10},
            "state_properties": {"topper": enum_prop(["0", "1", "2"])},
            "default_state": {"topper": "0"},
        }

    # 14. Hanukkah Menorah (0..9 candles)
    if name == "menorah":
        return {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {"hardness": 1.0, "sounds": METAL_SOUND, "occludes": False},
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "lit": bool_prop(),
                "candles": enum_prop([str(i) for i in range(10)]),
                "lit_candles": enum_prop([str(i) for i in range(10)]),
            },
            "default_state": {
                "facing": "north",
                "lit": "false",
                "candles": "0",
                "lit_candles": "0",
            },
        }

    # 15. Kwanzaa Kinara (0..7 candles)
    if name == "kinara":
        return {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {"hardness": 0.8, "sounds": WOOD_SOUND, "occludes": False},
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "lit": bool_prop(),
                "mkeka": bool_prop(),
                "candles": enum_prop([str(i) for i in range(8)]),
                "lit_candles": enum_prop([str(i) for i in range(8)]),
            },
            "default_state": {
                "facing": "north",
                "lit": "false",
                "mkeka": "false",
                "candles": "0",
                "lit_candles": "0",
            },
        }

    # 16. Kwanzaa Mkeka
    if name == "mkeka":
        return {
            "template": "minecraft:white_carpet",
            "item": True,
            "properties": {"hardness": 0.2, "sounds": WOOL_SOUND, "occludes": False},
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "chalice": bool_prop(),
                "corn": enum_prop(["0", "1", "2", "3"]),
            },
            "default_state": {"facing": "north", "chalice": "false", "corn": "0"},
        }

    # 17. Kwanzaa Mkeka with Kinara
    if name == "mkeka_with_kinara":
        return {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {"hardness": 0.8, "sounds": WOOD_SOUND, "occludes": False},
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "lit": bool_prop(),
                "mkeka": bool_prop(),
                "candles": enum_prop([str(i) for i in range(8)]),
                "lit_candles": enum_prop([str(i) for i in range(8)]),
            },
            "default_state": {
                "facing": "north",
                "lit": "false",
                "mkeka": "true",
                "candles": "0",
                "lit_candles": "0",
            },
        }

    # 18. Edible blocks
    if name == "sweet_potato_pie":
        return {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {"hardness": 0.5, "sounds": CAKE_SOUND, "occludes": False},
            "state_properties": {"bites": enum_prop([str(i) for i in range(9)])},
            "default_state": {"bites": "0"},
        }

    if name == "fruitcake":
        return {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {"hardness": 0.5, "sounds": CAKE_SOUND, "occludes": False},
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "bites": enum_prop([str(i) for i in range(9)]),
            },
            "default_state": {"facing": "north", "bites": "0"},
        }

    if name in ("ham_dinner", "stuffed_poultry_dinner", "cookie_tray", "harvest_tray"):
        return {
            "template": "minecraft:oak_planks",
            "item": True,
            "properties": {"hardness": 0.5, "sounds": CAKE_SOUND, "occludes": False},
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "bites": enum_prop([str(i) for i in range(8)]),
            },
            "default_state": {"facing": "north", "bites": "0"},
        }

    # 19. Present (drops festive loot!)
    if name == "present":
        return {
            "template": "minecraft:white_wool",
            "item": True,
            "properties": {"hardness": 0.4, "sounds": WOOL_SOUND, "occludes": False},
        }

    # 20. Connecting horizontal lights & garlands (facing + type)
    if "type" in bs_props and "facing" in bs_props:
        is_light = "lights" in name or "multi" in name
        props = {
            "hardness": 0.2,
            "sounds": GLASS_SOUND if is_light else LEAVES_SOUND,
            "occludes": False,
        }
        if is_light:
            props["light"] = 10
        return {
            "template": "minecraft:glass",
            "item": True,
            "properties": props,
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "type": enum_prop(LIGHTS_CONN_TYPES),
            },
            "default_state": {"facing": "north", "type": "default"},
        }

    # 21. Mantel deco with lit toggle
    if name in ("mantel_deco_ball", "mantel_deco_lantern", "mantel_deco_candles"):
        return {
            "template": "minecraft:glass",
            "item": True,
            "properties": {"hardness": 0.3, "sounds": GLASS_SOUND, "occludes": False},
            "state_properties": {
                "facing": enum_prop(HORIZ_FACINGS),
                "lit": bool_prop(),
            },
            "default_state": {"facing": "north", "lit": "false"},
        }

    # 22. Generic directional decor (wreaths, vertical garlands/lights, mugs, platters, dreidel, gelt, chalice, etc.)
    is_light = any(k in name for k in ("lights", "multi", "icicle", "twinkling"))
    sound = (
        GLASS_SOUND
        if is_light or "mug" in name
        else STONE_SOUND
        if "platter" in name or "chalice" in name or "gelt" in name
        else LEAVES_SOUND
        if "garland" in name or "wreath" in name
        else WOOD_SOUND
    )
    props = {"hardness": 0.3, "sounds": sound, "occludes": False}
    if is_light:
        props["light"] = 10
    decl = {
        "template": "minecraft:glass",
        "item": True,
        "properties": props,
    }
    if "facing" in bs_props:
        decl["state_properties"] = {"facing": enum_prop(HORIZ_FACINGS)}
        decl["default_state"] = {"facing": "north"}
    return decl


def item_decl(name: str) -> dict:
    """Build a clean-room Horizon 26.4.1 `horizon/item/<name>.json` declaration."""
    # Spawn egg
    if name == "christmas_creeper_spawn_egg":
        return {"template": "minecraft:creeper_spawn_egg"}

    # Music discs
    if name in ("christmas_music_disc_1", "christmas_music_disc_2"):
        song = "christmas_disc_1" if name.endswith("_1") else "christmas_disc_2"
        return {
            "template": "minecraft:music_disc_cat",
            "max_stack_size": 1,
            "components": {"minecraft:jukebox_playable": f"{NS}:{song}"},
        }

    # Foods & drinks
    if name in FOOD_TEMPLATES:
        return {"template": FOOD_TEMPLATES[name]}

    # Smithing templates
    if name.endswith("_upgrade_smithing_template"):
        return {"template": "minecraft:netherite_upgrade_smithing_template"}

    # Armor pieces (4 tiers x 8 pieces = 32 items)
    slot = None
    if "santa_hat" in name or "reindeer_ears" in name:
        slot = "helmet"
    elif "sweater" in name:
        slot = "chestplate"
    elif "pajama_pants" in name:
        slot = "leggings"
    elif "slippers" in name:
        slot = "boots"

    if slot is not None:
        if name.startswith("reinforced_"):
            tier = "netherite"
        elif name.endswith("_iron"):
            tier = "iron"
        elif name.endswith("_leather"):
            tier = "leather"
        else:
            tier = "diamond"
        return {"template": f"minecraft:{tier}_{slot}"}

    # Manual / crafting materials / light templates
    if name == "merrymanual":
        return {"template": "minecraft:book", "max_stack_size": 1}

    return {"template": "minecraft:paper"}


def ingredient_26(value):
    if isinstance(value, str):
        return value
    if isinstance(value, list):
        return [ingredient_26(v) for v in value]
    if isinstance(value, dict):
        if "item" in value:
            return value["item"]
        if "tag" in value:
            t = value["tag"]
            return t if t.startswith("#") else f"#{t}"
    return value


def convert_recipe_26(obj: dict) -> dict:
    out = cc.strip_neoforge_conditions(obj)
    rtype = out.get("type", "")
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: ingredient_26(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [ingredient_26(v) for v in out["ingredients"]]
    elif rtype == "minecraft:smelting" and "ingredient" in out:
        out["ingredient"] = ingredient_26(out["ingredient"])
    elif rtype == "minecraft:smithing_transform":
        for k in ("template", "base", "addition"):
            if k in out:
                out[k] = ingredient_26(out[k])
    return out


def loot_condition_26(cond: dict):
    kind = cond.get("condition")
    if kind == "minecraft:match_tool":
        pred = cond.get("predicate", {})
        if pred.get("items") in ("minecraft:shears", ["minecraft:shears"]):
            return "minecraft:tool/can_shear"
        if "minecraft:silk_touch" in json.dumps(pred):
            return "minecraft:tool/can_silk_touch"
    if kind == "minecraft:block_state_property":
        return {
            "type": "minecraft:match_block",
            "blocks": cond["block"],
            "state": cond.get("properties", {}),
        }
    out = {"type": kind}
    for k, v in cond.items():
        if k == "term":
            out[k] = loot_condition_26(v)
        elif k == "terms":
            out[k] = [loot_condition_26(c) for c in v]
        elif k != "condition":
            out[k] = loot_26(v)
    return out


def _int_if_whole(v):
    if isinstance(v, float) and v.is_integer():
        return int(v)
    return v


def loot_26(node):
    if isinstance(node, list):
        return [loot_26(n) for n in node]
    if not isinstance(node, dict):
        return node
    out = {}
    for k, v in node.items():
        if k == "neoforge:conditions":
            continue
        elif k == "conditions":
            conds = [loot_condition_26(c) for c in v]
            out["condition"] = conds[0] if len(conds) == 1 else {"type": "minecraft:all_of", "terms": conds}
        elif k == "functions":
            mods = []
            for f in v:
                mf = loot_26({("type" if fk == "function" else fk): fv for fk, fv in f.items()})
                if mf.get("type") == "minecraft:set_count":
                    if mf.get("add") is False:
                        mf.pop("add", None)
                    c = mf.get("count")
                    if isinstance(c, dict) and c.get("type") == "minecraft:uniform":
                        c["min"] = _int_if_whole(c.get("min"))
                        c["max"] = _int_if_whole(c.get("max"))
                    else:
                        mf["count"] = _int_if_whole(c)
                mods.append(mf)
            out["modifier"] = mods
        elif k == "bonus_rolls" and not v:
            continue
        elif k == "rolls":
            out[k] = _int_if_whole(v)
        else:
            out[k] = loot_26(v)
    return out


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Minimal clean-room RGBA PNG encoder using stdlib struct+zlib."""
    path.parent.mkdir(parents=True, exist_ok=True)
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for x in range(width):
            r, g, b, a = pixels[y * width + x]
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.write_bytes(png)


def _clamp_u8(v: int) -> int:
    return max(0, min(255, v))


def generate_cleanroom_compat_assets() -> tuple[int, int]:
    """Generate clean-room procedural PNGs and model overrides replacing absent happyhallows refs.

    Covers all 40 mantel models (20 pine wood variants + 20 Halloween deco garlands) and 9
    compat textures so zero textures are missing and zero external namespaces are referenced.
    """
    compat_dir = ASSETS_DIR / NS / "textures" / "block" / "compat"
    compat_dir.mkdir(parents=True, exist_ok=True)

    # 1. Four clean-room stripped pine wood grain 16x16 textures
    wood_palettes = {
        "stripped_pine_log": (196, 162, 114),
        "stripped_exposed_pine_log": (176, 138, 96),
        "stripped_weathered_pine_log": (132, 120, 102),
        "stripped_aged_pine_log": (96, 74, 56),
    }
    tex_names: list[str] = []
    for name, (br, bg, bb) in wood_palettes.items():
        px: list[tuple[int, int, int, int]] = []
        for y in range(16):
            for x in range(16):
                # Subtle vertical grain + knots (deterministic clean-room pattern)
                streak = ((x * 3 + (y // 3)) % 5) - 2
                fine = 1 if ((x * 7 + y * 5) % 11 == 0) else 0
                delta = streak * 5 + fine * 4
                if x in (0, 15):
                    delta -= 8
                px.append((_clamp_u8(br + delta), _clamp_u8(bg + delta), _clamp_u8(bb + delta), 255))
        write_png_rgba(compat_dir / f"{name}.png", 16, 16, px)
        tex_names.append(f"{NS}:block/compat/{name}")

    # 2. Clean-room cobweb string (horizontal cord stripe with soft highlight)
    px = []
    for y in range(16):
        for x in range(16):
            if y in (6, 9):
                px.append((210, 210, 218, 220))
            elif y in (7, 8):
                c = 236 if (x + y) % 2 == 0 else 222
                px.append((c, c, min(255, c + 6), 255))
            else:
                px.append((0, 0, 0, 0))
    write_png_rgba(compat_dir / "cobweb_string.png", 16, 16, px)
    tex_names.append(f"{NS}:block/compat/cobweb_string")

    # 3. Clean-room sparse half-cobweb lattice
    px = []
    for y in range(16):
        for x in range(16):
            on_diag = abs(x - y) == 0 or abs((15 - x) - y) == 0
            on_arc = y in (2, 7, 12) and (x % 3 != 1)
            on_edge = x in (0, 15) and y < 12
            if on_diag or (on_arc and y <= 12) or on_edge:
                px.append((228, 228, 236, 210))
            else:
                px.append((0, 0, 0, 0))
    write_png_rgba(compat_dir / "cobweb_half.png", 16, 16, px)
    tex_names.append(f"{NS}:block/compat/cobweb_half")

    # 4. Clean-room bat charm sprite
    bat_rows = [
        "................",
        "................",
        "...#........#...",
        "..###..##..###..",
        ".#####.##.#####.",
        "####.#.##.#.####",
        "###..######..###",
        "##...######...##",
        "#....#.##.#....#",
        "......####......",
        ".......##.......",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    px = []
    for y, row in enumerate(bat_rows):
        for x, ch in enumerate(row):
            if ch == "#":
                eye = y == 6 and x in (6, 9)
                if eye:
                    px.append((238, 178, 52, 255))
                else:
                    sh = 44 if (x + y) % 3 == 0 else 32
                    px.append((sh, sh - 4, sh + 10, 255))
            else:
                px.append((0, 0, 0, 0))
    write_png_rgba(compat_dir / "bat.png", 16, 16, px)
    tex_names.append(f"{NS}:block/compat/bat")

    # 5. Clean-room mini pumpkin charm sprite
    px = []
    for y in range(16):
        for x in range(16):
            if y in (1, 2) and x in (7, 8):
                px.append((84, 122, 48, 255))
            elif 3 <= y <= 13 and 2 <= x <= 13 and not ((y in (3, 13)) and (x in (2, 13))):
                eye = y in (6, 7) and x in (4, 5, 10, 11)
                mouth = (y == 10 and x in (5, 7, 8, 10)) or (y == 11 and x in (6, 9))
                if eye or mouth:
                    px.append((255, 224, 92, 255))
                else:
                    rib = -14 if x in (5, 10) else (10 if x in (7, 8) else 0)
                    px.append((_clamp_u8(224 + rib), _clamp_u8(116 + rib), _clamp_u8(24 + rib // 2), 255))
            else:
                px.append((0, 0, 0, 0))
    write_png_rgba(compat_dir / "pumpkin_head.png", 16, 16, px)
    tex_names.append(f"{NS}:block/compat/pumpkin_head")

    # 6. Clean-room mini skull charm sprite
    px = []
    for y in range(16):
        for x in range(16):
            in_cranium = 2 <= y <= 10 and 3 <= x <= 12 and not (y == 2 and x in (3, 12))
            in_jaw = 11 <= y <= 13 and 5 <= x <= 10
            if in_cranium or in_jaw:
                eye = y in (6, 7) and x in (5, 6, 9, 10)
                nose = y == 8 and x in (7, 8)
                tooth_gap = y == 12 and x in (6, 8, 10)
                if eye or nose or tooth_gap:
                    px.append((42, 42, 48, 255))
                else:
                    sh = -12 if y >= 11 or x in (3, 12) else 0
                    px.append((_clamp_u8(228 + sh), _clamp_u8(224 + sh), _clamp_u8(208 + sh), 255))
            else:
                px.append((0, 0, 0, 0))
    write_png_rgba(compat_dir / "skele_head.png", 16, 16, px)
    tex_names.append(f"{NS}:block/compat/skele_head")

    # 7. Clean-room 20 pine mantel wood model overrides (inherit upstream geometry templates)
    mantel_parts = {
        "left_leg": "mantel_leg_left",
        "right_leg": "mantel_leg_right",
        "top_left": "mantel_top_left",
        "top_middle": "mantel_top_middle",
        "top_right": "mantel_top_right",
    }
    models_written = 0
    for variant in ("pine", "exposed_pine", "weathered_pine", "aged_pine"):
        for suffix, tmpl in mantel_parts.items():
            out_path = ASSETS_DIR / NS / "models" / "block" / "mantels" / variant / f"{variant}_mantel_{suffix}.json"
            cc.write_json(
                out_path,
                {
                    "parent": f"{NS}:block/mantels/template/{tmpl}",
                    "render_type": "cutout",
                    "textures": {
                        "wood": f"{NS}:block/compat/stripped_{variant}_log",
                        "particle": "#wood",
                    },
                },
            )
            models_written += 1

    # 8. Clean-room 20 Halloween mantel deco model overrides (simple front cord + hanging charms)
    def flat_quad(f: list[float], t: list[float], tex_ref: str) -> dict:
        return {
            "from": f,
            "to": t,
            "faces": {
                "north": {"uv": [0, 0, 16, 16], "texture": tex_ref},
                "south": {"uv": [0, 0, 16, 16], "texture": tex_ref},
            },
        }

    def deco_elements(kind: str, placement: str) -> list[dict]:
        elems: list[dict] = []
        if placement == "horizontal":
            elems.append(flat_quad([0, 12.0, 14.2], [16, 13.0, 14.2], "#string"))
            if kind != "cobweb":
                for cx in (2.0, 6.5, 11.0):
                    elems.append(flat_quad([cx, 8.8, 14.28], [cx + 3.0, 11.8, 14.28], "#charm"))
            else:
                elems.append(flat_quad([1.0, 9.0, 14.25], [6.0, 13.0, 14.25], "#particle"))
                elems.append(flat_quad([10.0, 9.0, 14.25], [15.0, 13.0, 14.25], "#particle"))
        elif placement == "corner_left":
            elems.append(flat_quad([1.5, 12.0, 14.2], [16, 13.0, 14.2], "#string"))
            elems.append(flat_quad([1.5, 0, 14.2], [2.5, 12.5, 14.2], "#string"))
            if kind != "cobweb":
                elems.append(flat_quad([7.0, 8.8, 14.28], [10.0, 11.8, 14.28], "#charm"))
                elems.append(flat_quad([1.0, 4.0, 14.28], [4.0, 7.0, 14.28], "#charm"))
            else:
                elems.append(flat_quad([1.5, 7.0, 14.25], [7.5, 13.0, 14.25], "#particle"))
        elif placement == "corner_right":
            elems.append(flat_quad([0, 12.0, 14.2], [14.5, 13.0, 14.2], "#string"))
            elems.append(flat_quad([13.5, 0, 14.2], [14.5, 12.5, 14.2], "#string"))
            if kind != "cobweb":
                elems.append(flat_quad([6.0, 8.8, 14.28], [9.0, 11.8, 14.28], "#charm"))
                elems.append(flat_quad([12.0, 4.0, 14.28], [15.0, 7.0, 14.28], "#charm"))
            else:
                elems.append(flat_quad([8.5, 7.0, 14.25], [14.5, 13.0, 14.25], "#particle"))
        elif placement == "leg_left":
            elems.append(flat_quad([1.5, 0, 14.2], [2.5, 16, 14.2], "#string"))
            if kind != "cobweb":
                elems.append(flat_quad([0.5, 10.0, 14.28], [3.5, 13.0, 14.28], "#charm"))
                elems.append(flat_quad([0.5, 3.0, 14.28], [3.5, 6.0, 14.28], "#charm"))
            else:
                elems.append(flat_quad([1.0, 6.0, 14.25], [5.0, 11.0, 14.25], "#particle"))
        else:  # leg_right
            elems.append(flat_quad([13.5, 0, 14.2], [14.5, 16, 14.2], "#string"))
            if kind != "cobweb":
                elems.append(flat_quad([12.5, 10.0, 14.28], [15.5, 13.0, 14.28], "#charm"))
                elems.append(flat_quad([12.5, 3.0, 14.28], [15.5, 6.0, 14.28], "#charm"))
            else:
                elems.append(flat_quad([11.0, 6.0, 14.25], [15.0, 11.0, 14.25], "#particle"))
        return elems

    deco_charms = {
        "bat": f"{NS}:block/compat/bat",
        "cobweb": None,
        "pumpkin": f"{NS}:block/compat/pumpkin_head",
        "skull": f"{NS}:block/compat/skele_head",
    }
    placements = [
        ("corner", "corner_left"),
        ("corner", "corner_right"),
        ("horiz", "horizontal"),
        ("vert", "leg_left"),
        ("vert", "leg_right"),
    ]
    for kind, charm_tex in deco_charms.items():
        for subdir, place in placements:
            tex = {
                "string": f"{NS}:block/compat/cobweb_string",
                "particle": f"{NS}:block/compat/cobweb_half",
            }
            if charm_tex is not None:
                tex["charm"] = charm_tex
            out_path = (
                ASSETS_DIR / NS / "models" / "block" / "mantels" / "deco" / subdir
                / f"garland_{kind}_mantel_{place}.json"
            )
            cc.write_json(
                out_path,
                {
                    "parent": "minecraft:block/block",
                    "render_type": "cutout",
                    "textures": tex,
                    "elements": deco_elements(kind, place),
                },
            )
            models_written += 1

    # 9. Atlas registration for our clean-room compat sprites
    cc.write_json(
        ASSETS_DIR / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": r}
                for r in tex_names
            ]
        },
    )
    return len(tex_names), models_written


def convert_advancement_26(obj: dict) -> dict | None:
    """Convert a 1.21.1 recipe-unlock advancement to 26.4.1 format (`recipes` plural)."""
    out = dict(obj)
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        new_crit = {}
        for ck, cv in criteria.items():
            if not isinstance(cv, dict):
                new_crit[ck] = cv
                continue
            trig = cv.get("trigger", "")
            if trig.startswith("neoforge:") or trig.startswith("forge:"):
                return None
            nv = dict(cv)
            if trig == "minecraft:recipe_unlocked" and isinstance(nv.get("conditions"), dict):
                conds = dict(nv["conditions"])
                if "recipe" in conds and "recipes" not in conds:
                    conds["recipes"] = conds.pop("recipe")
                nv["conditions"] = conds
            new_crit[ck] = nv
        out["criteria"] = new_crit
    return out


def has_foreign_ref(txt: str) -> bool:
    for ns in re.findall(r'"([a-z0-9_]+):[a-z0-9_/]+"', txt):
        if ns in ABSENT_MOD_NAMESPACES:
            return True
    return False


def main() -> None:
    if not JAR_PATH.is_file():
        raise FileNotFoundError(f"Source jar missing: {JAR_PATH}")

    # Clean generated output dirs while preserving strict ARR isolation.
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    blocks = extract_registered_ids("com.mamailes.merrymaking.init.MMBlocks")
    items = extract_registered_ids("com.mamailes.merrymaking.init.MMItems")
    print(f"Found {len(blocks)} MMBlocks and {len(items)} MMItems in jar bytecode")

    with zipfile.ZipFile(JAR_PATH) as z:
        names = set(z.namelist())

        # Read ONLY property keys/values from blockstates metadata to keep state_properties aligned.
        bs_props_map: dict[str, dict[str, list[str]]] = {}
        for b in blocks:
            p = f"assets/{NS}/blockstates/{b}.json"
            props: dict[str, set[str]] = {}
            if p in names:
                bs = json.loads(z.read(p))
                for k in bs.get("variants", {}):
                    if not k:
                        continue
                    for part in k.split(","):
                        pk, pv = part.split("=", 1)
                        props.setdefault(pk, set()).add(pv.lower())
                for m in bs.get("multipart", []):
                    when = m.get("when", {})
                    for c in when.get("OR", [when]):
                        if not isinstance(c, dict):
                            continue
                        for pk, pv in c.items():
                            if pk in ("OR", "AND"):
                                continue
                            for v in str(pv).split("|"):
                                props.setdefault(pk, set()).add(v.lower())
            bs_props_map[b] = {k: sorted(vs) for k, vs in props.items()}

        # 1. Horizon block declarations
        for b in blocks:
            cc.write_json(
                DATA_DIR / NS / "horizon" / "block" / f"{b}.json",
                block_decl(b, bs_props_map[b]),
            )

        # 2. Horizon item declarations
        for it in items:
            cc.write_json(
                DATA_DIR / NS / "horizon" / "item" / f"{it}.json",
                item_decl(it),
            )

        # 3. Clean-room Horizon 26.4.1 item model definition pointers (zero upstream assets copied!)
        for it in sorted(set(blocks) | set(items)):
            cc.write_item_definition(MOD_DIR, NS, it)

        # 4. Entity type declaration: Christmas Creeper
        cc.write_json(
            DATA_DIR / NS / "horizon" / "entity_type" / "christmas_creeper.json",
            {
                "template": "minecraft:creeper",
                "attributes": {
                    "minecraft:max_health": 20.0,
                    "minecraft:movement_speed": 0.25,
                    "minecraft:follow_range": 16.0,
                },
            },
        )

        # 5. Creative tab
        tab_items = [f"{NS}:{it}" for it in items] + [f"{NS}:{b}" for b in blocks]
        cc.write_json(
            DATA_DIR / NS / "horizon" / "creative_tab" / f"{NS}.json",
            {
                "title": "Mama's MerryMaking",
                "icon": f"{NS}:present",
                "items": tab_items,
            },
        )

        # 6. Recipes (move minecraft/recipe/* smithing recipes into merrymaking/recipe/* to avoid foreign ns collision)
        recipes_written = 0
        recipes_skipped = 0
        emitted_recipes: set[str] = set()
        for n in sorted(names):
            if not n.endswith(".json"):
                continue
            if n.startswith(f"data/{NS}/recipe/") or n.startswith("data/minecraft/recipe/"):
                raw = z.read(n).decode("utf-8")
                if has_foreign_ref(raw):
                    recipes_skipped += 1
                    continue
                obj = convert_recipe_26(json.loads(raw))
                fname = Path(n).name
                cc.write_json(DATA_DIR / NS / "recipe" / fname, obj)
                emitted_recipes.add(f"{NS}:{Path(n).stem}")
                recipes_written += 1

        # 6b. Recipe-unlock advancements (26.4.1 `recipes` plural; skip absent-mod & Patchouli book grant)
        adv_written = 0
        adv_skipped = 0
        for n in sorted(names):
            if not n.endswith(".json"):
                continue
            if n.startswith(f"data/{NS}/advancement/") or n.startswith("data/minecraft/advancement/"):
                if "grant_book_on_first_join" in n:
                    adv_skipped += 1
                    continue
                raw = z.read(n).decode("utf-8")
                if has_foreign_ref(raw):
                    adv_skipped += 1
                    continue
                obj = convert_advancement_26(json.loads(raw))
                if obj is None:
                    adv_skipped += 1
                    continue
                # Rewrite smithing recipe IDs moved into merrymaking namespace and skip orphaned recipe unlocks
                rec_ok = True
                for ck, cv in (obj.get("criteria") or {}).items():
                    if isinstance(cv, dict) and cv.get("trigger") == "minecraft:recipe_unlocked":
                        conds = cv.get("conditions") or {}
                        rid = conds.get("recipes")
                        if isinstance(rid, str):
                            if rid.startswith("minecraft:") and f"{NS}:{rid.split(':', 1)[1]}" in emitted_recipes:
                                conds["recipes"] = f"{NS}:{rid.split(':', 1)[1]}"
                            elif rid.startswith(f"{NS}:") and rid not in emitted_recipes:
                                rec_ok = False
                rewards = obj.get("rewards")
                if isinstance(rewards, dict) and isinstance(rewards.get("recipes"), list):
                    fixed_r = []
                    for r in rewards["recipes"]:
                        if r.startswith("minecraft:") and f"{NS}:{r.split(':', 1)[1]}" in emitted_recipes:
                            fixed_r.append(f"{NS}:{r.split(':', 1)[1]}")
                        elif r.startswith(f"{NS}:") and r not in emitted_recipes:
                            rec_ok = False
                        else:
                            fixed_r.append(r)
                    rewards["recipes"] = fixed_r
                if not rec_ok:
                    adv_skipped += 1
                    continue
                rel = n.split("advancement/", 1)[1]
                cc.write_json(DATA_DIR / NS / "advancement" / rel, obj)
                adv_written += 1

        # 7. Loot tables (26.4.1 format: match_block, condition, modifier)
        loot_written = 0
        loot_skipped = 0
        block_set = set(blocks)
        covered_blocks: set[str] = set()
        for n in sorted(names):
            if n.startswith(f"data/{NS}/loot_table/") and n.endswith(".json"):
                raw = z.read(n).decode("utf-8")
                if has_foreign_ref(raw):
                    loot_skipped += 1
                    continue
                rel = n[len(f"data/{NS}/loot_table/"):]
                if rel.startswith("blocks/"):
                    bid = Path(rel).stem
                    if bid not in block_set:
                        continue
                    covered_blocks.add(bid)
                obj = loot_26(json.loads(raw))
                cc.write_json(DATA_DIR / NS / "loot_table" / rel, obj)
                loot_written += 1

        # Ensure present and any uncovered block has a clean self-drop fallback table
        for b in sorted(block_set - covered_blocks):
            cc.write_json(
                DATA_DIR / NS / "loot_table" / "blocks" / f"{b}.json",
                {
                    "type": "minecraft:block",
                    "random_sequence": f"{NS}:blocks/{b}",
                    "pools": [
                        {
                            "rolls": 1,
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [{"type": "minecraft:item", "name": f"{NS}:{b}"}],
                        }
                    ],
                },
            )
            loot_written += 1

        # 8. Jukebox songs
        songs_written = 0
        for n in sorted(names):
            if n.startswith(f"data/{NS}/jukebox_song/") and n.endswith(".json"):
                obj = json.loads(z.read(n).decode("utf-8"))
                cc.write_json(DATA_DIR / NS / "jukebox_song" / Path(n).name, obj)
                songs_written += 1

        # 9. Worldgen features (26.4.1 paths: worldgen/feature/ and worldgen/placed_feature/)
        holly = json.loads(z.read(f"data/{NS}/worldgen/configured_feature/holly_tree.json"))["config"]
        cc.write_json(
            DATA_DIR / NS / "worldgen" / "feature" / "holly_tree.json",
            {
                "type": "minecraft:tree",
                "below_trunk_provider": "minecraft:soil_beneath_tree",
                "decorators": holly["decorators"],
                "foliage_placer": holly["foliage_placer"],
                "foliage_provider": {
                    "id": holly["foliage_provider"]["state"]["Name"],
                    "properties": holly["foliage_provider"]["state"]["Properties"],
                },
                "ignore_vines": holly["ignore_vines"],
                "minimum_size": holly["minimum_size"],
                "trunk_placer": holly["trunk_placer"],
                "trunk_provider": {
                    "id": holly["trunk_provider"]["state"]["Name"],
                    "properties": holly["trunk_provider"]["state"]["Properties"],
                },
            },
        )
        small_spruce = json.loads(
            z.read(f"data/{NS}/worldgen/configured_feature/small_spruce_tree.json")
        )
        cc.write_json(
            DATA_DIR / NS / "worldgen" / "feature" / "small_spruce_tree.json",
            small_spruce,
        )
        for pf in ("holly_placement.json", "small_spruce_placement.json"):
            obj = json.loads(z.read(f"data/{NS}/worldgen/placed_feature/{pf}"))
            cc.write_json(DATA_DIR / NS / "worldgen" / "placed_feature" / pf, obj)

        # 10. Minecraft tags (normalize plural tags/items/ -> tags/item/, filter unknown blocks/items)
        tags_written = 0
        for n in sorted(names):
            if n.startswith("data/minecraft/tags/") and n.endswith(".json"):
                out_rel = n.replace("/tags/items/", "/tags/item/").replace("/tags/blocks/", "/tags/block/")
                obj = json.loads(z.read(n).decode("utf-8"))
                vals = []
                for v in obj.get("values", []):
                    vid = v["id"] if isinstance(v, dict) else v
                    if vid.startswith(f"{NS}:"):
                        short = vid.split(":", 1)[1]
                        if "/block/" in out_rel and short not in block_set:
                            continue
                        if "/item/" in out_rel and short not in block_set and short not in set(items):
                            continue
                    vals.append(v)
                obj["values"] = vals
                cc.write_json(MOD_DIR / out_rel, obj)
                tags_written += 1

    # Generate clean-room procedural compat textures & mantel model overrides (fixes all 75 happyhallows refs)
    compat_tex, compat_models = generate_cleanroom_compat_assets()

    # Strict ARR audit: confirm NO forbidden upstream asset directories were created!
    forbidden = ("blockstates", "sounds", "lang", "geo", "animations", "patchouli_books")
    for sub in forbidden:
        p = ASSETS_DIR / NS / sub
        if p.exists():
            raise RuntimeError(f"ARR VIOLATION: {p} must not exist!")
    # Only clean-room textures/block/compat/ and models/block/mantels/ are allowed in mod/assets/merrymaking/
    for p in (ASSETS_DIR / NS).rglob("*"):
        if not p.is_file():
            continue
        rel = p.relative_to(ASSETS_DIR / NS).as_posix()
        if not (rel.startswith("items/") or rel.startswith("textures/block/compat/") or rel.startswith("models/block/mantels/")):
            raise RuntimeError(f"ARR VIOLATION: unexpected asset file {rel}")

    print(
        f"[ARR_USE_JAR] blocks={len(blocks)} items={len(items)} "
        f"item_defs={len(set(blocks)|set(items))} recipes={recipes_written} (skipped={recipes_skipped}) "
        f"advancements={adv_written} (skipped={adv_skipped}) "
        f"loot={loot_written} (skipped={loot_skipped}) songs={songs_written} tags={tags_written} worldgen=4 "
        f"compat_tex={compat_tex} compat_models={compat_models}"
    )


if __name__ == "__main__":
    main()
