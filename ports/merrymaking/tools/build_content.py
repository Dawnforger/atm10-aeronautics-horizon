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
import subprocess
import sys
import zipfile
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
            out["modifier"] = [
                loot_26({("type" if fk == "function" else fk): fv for fk, fv in f.items()})
                for f in v
            ]
        elif k == "bonus_rolls" and not v:
            continue
        else:
            out[k] = loot_26(v)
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
                "title": "itemGroup.merrymaking.merrymaking",
                "icon": f"{NS}:present",
                "items": tab_items,
            },
        )

        # 6. Recipes (move minecraft/recipe/* smithing recipes into merrymaking/recipe/* to avoid foreign ns collision)
        recipes_written = 0
        recipes_skipped = 0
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
                recipes_written += 1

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

    # Strict ARR audit: confirm NO upstream asset directories were created!
    forbidden = ("textures", "models", "blockstates", "sounds", "lang", "geo", "animations", "patchouli_books")
    for sub in forbidden:
        p = ASSETS_DIR / NS / sub
        if p.exists():
            raise RuntimeError(f"ARR VIOLATION: {p} must not exist!")

    print(
        f"[ARR_USE_JAR] blocks={len(blocks)} items={len(items)} "
        f"item_defs={len(set(blocks)|set(items))} recipes={recipes_written} (skipped={recipes_skipped}) "
        f"loot={loot_written} (skipped={loot_skipped}) songs={songs_written} tags={tags_written} worldgen=4"
    )


if __name__ == "__main__":
    main()
