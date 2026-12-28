#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations and normalized data for Macaw's Holidays.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, blockstates, or lang files into mod/assets/.
- Assets are supplied exclusively via the player's verified local jar (`[[jar]]` in
  horizon-mod.toml with `take = ["assets/mcwholidays"]`).
- Generates clean-room `data/mcwholidays/horizon/{block,item,creative_tab}/*.json` declarations,
  clean-room `assets/mcwholidays/items/*.json` 26.4.1 model pointers, and Horizon-normalized
  recipes, loot tables, advancements, and vanilla tags.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mcw-holidays-1.1.2-mc1.21.1neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
CATALOG_PATH = Path(__file__).resolve().parent / "catalog.json"

# Exact upstream constants verified from bytecode inspection.
CANDY_CANE_NUTRITION = 2
CANDY_CANE_SATURATION = 0.8  # nutrition(2) * saturationModifier(0.2) * 2.0
CANDY_CANE_CONSUME_SECONDS = 0.8  # FoodProperties.Builder.fast()

CARVED_PUMPKIN_TEMPLATES = {
    "carved_friendly_pumpkin": "minecraft:carved_pumpkin",
    "carved_screaming_pumpkin": "minecraft:carved_pumpkin",
    "carved_evil_pumpkin": "minecraft:carved_pumpkin",
    "carved_shocked_pumpkin": "minecraft:carved_pumpkin",
    "carved_smile_pumpkin": "minecraft:carved_pumpkin",
    "lit_friendly_pumpkin": "minecraft:jack_o_lantern",
    "lit_screaming_pumpkin": "minecraft:jack_o_lantern",
    "lit_evil_pumpkin": "minecraft:jack_o_lantern",
    "lit_shocked_pumpkin": "minecraft:jack_o_lantern",
    "lit_smile_pumpkin": "minecraft:jack_o_lantern",
}

FACING_VALUES = ["north", "south", "east", "west"]
FACE_VALUES = ["floor", "wall", "ceiling"]
GARLAND_SHAPES = ["straight", "inner_left", "inner_right", "outer_left", "outer_right"]
CANDY_PARTS = ["bottom", "top"]


def choose_template_and_states(name: str, info: dict) -> tuple[str, dict, dict, dict]:
    """Return (template, properties, state_properties, default_state) for a block."""
    cls = info["cls"]
    props: dict = {}
    state_props: dict = {}
    default_state: dict = {}

    if info.get("strength") is not None:
        h, r = info["strength"]
        props["hardness"] = float(h)
        props["explosion_resistance"] = float(r)
    if info.get("sound_block"):
        props["sounds"] = info["sound_block"]
    if info.get("light", 0) > 0:
        props["light"] = int(info["light"])
    if info.get("req_tool"):
        props["requires_tool"] = True
    if info.get("ignited"):
        props["ignited_by_lava"] = True

    if cls == "StairBlock":
        template = "minecraft:oak_stairs"
    elif cls == "SlabBlock":
        template = "minecraft:oak_slab"
    elif cls == "DoublePlantBlock":
        template = "minecraft:large_fern" if "fern" in name else "minecraft:tall_grass"
        props["occludes"] = False
    elif cls == "TallGrassBlock":
        template = "minecraft:fern" if "fern" in name else "minecraft:short_grass"
        props["occludes"] = False
    elif cls == "GrassBlock":
        template = "minecraft:grass_block"
    elif cls == "UnmeltableSnowLayer":
        template = "minecraft:snow"
        # UnmeltableSnowLayer overrides randomTick to a no-op so it never melts.
        props["random_ticks"] = False
        props["occludes"] = False
    elif cls.startswith("BlockInit$"):
        template = "minecraft:spruce_leaves" if info.get("copy") == "SPRUCE_LEAVES" else "minecraft:oak_leaves"
        props["occludes"] = False
    elif cls == "CarvedPumpkinBlock":
        template = CARVED_PUMPKIN_TEMPLATES[name]
    elif cls == "WebBlock":
        template = "minecraft:cobweb"
        props["occludes"] = False
    elif cls == "SixDirectionalWeb":
        template = "minecraft:cobweb"
        props["occludes"] = False
        state_props["face"] = {"type": "enum", "values": FACE_VALUES}
        state_props["facing"] = {"type": "enum", "values": FACING_VALUES}
        default_state = {"face": "wall", "facing": "north"}
    elif cls in ("SixDirectionalCarpet", "SixDirectionalLeaves", "Ornament"):
        template = "minecraft:stone"
        props["occludes"] = False
        state_props["face"] = {"type": "enum", "values": FACE_VALUES}
        state_props["facing"] = {"type": "enum", "values": FACING_VALUES}
        default_state = {"face": "floor", "facing": "north"}
    elif cls == "Garland":
        template = "minecraft:stone"
        props["occludes"] = False
        state_props["facing"] = {"type": "enum", "values": FACING_VALUES}
        state_props["shape"] = {"type": "enum", "values": GARLAND_SHAPES}
        default_state = {"facing": "north", "shape": "straight"}
    elif cls == "StringLights":
        template = "minecraft:stone"
        props["occludes"] = False
        state_props["facing"] = {"type": "enum", "values": FACING_VALUES}
        state_props["twinkle"] = {"type": "boolean"}
        default_state = {"facing": "north", "twinkle": "false"}
    elif cls == "SlimCane":
        template = "minecraft:stone"
        props["occludes"] = False
        state_props["facing"] = {"type": "enum", "values": FACING_VALUES}
        state_props["part"] = {"type": "enum", "values": CANDY_PARTS}
        default_state = {"facing": "north", "part": "top"}
    elif cls in ("Block", "CrossTextureBlock", "Pine"):
        template = "minecraft:stone"
        if cls != "Block" or info.get("no_occ"):
            props["occludes"] = False
    else:
        # All FacingBlock subclasses (decorations, presents, snowmen, ghosts, bats, stockings, etc.).
        template = "minecraft:stone"
        props["occludes"] = False
        state_props["facing"] = {"type": "enum", "values": FACING_VALUES}
        default_state = {"facing": "north"}

    return template, props, state_props, default_state


def convert_ingredient_26(val: object) -> object:
    """Convert a 1.21.1 recipe ingredient (`{"item": "..."}` / `{"tag": "..."}`) to 26.4.1 string."""
    if isinstance(val, dict):
        if "item" in val and isinstance(val["item"], str):
            return val["item"]
        if "tag" in val and isinstance(val["tag"], str):
            t = val["tag"]
            return t if t.startswith("#") else f"#{t}"
        return val
    if isinstance(val, list):
        return [convert_ingredient_26(v) for v in val]
    return val


def convert_recipe_26(obj: dict) -> dict:
    """Normalize a 1.21.1 recipe dict to Horizon 26.4.1 format."""
    out = cc.strip_neoforge_conditions(obj)
    rtype = out.get("type", "")
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: convert_ingredient_26(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [convert_ingredient_26(v) for v in out["ingredients"]]
    elif rtype == "minecraft:stonecutting" and "ingredient" in out:
        out["ingredient"] = convert_ingredient_26(out["ingredient"])
    return out


def convert_loot_node(node: object) -> object:
    """Recursively normalize loot table nodes/conditions for Horizon 26.4.1."""
    if isinstance(node, list):
        return [convert_loot_node(x) for x in node]
    if not isinstance(node, dict):
        return node
    out = {}
    for k, v in node.items():
        if k in ("neoforge:conditions", "forge:conditions"):
            continue
        out[k] = convert_loot_node(v)
    cond = out.get("condition")
    if isinstance(cond, str) and cond in ("minecraft:block_state_property", "block_state_property"):
        out["condition"] = "minecraft:match_block"
        if "block" in out and "blocks" not in out:
            out["blocks"] = out.pop("block")
        if "properties" in out and "state" not in out:
            out["state"] = out.pop("properties")
    return out


def ensure_client_jar_layer() -> None:
    """Ensure horizon-mod.toml declares the client-only [[jar]] layer for ARR assets."""
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/mcwholidays"])


def main() -> None:
    catalog = json.loads(CATALOG_PATH.read_text(encoding="utf-8"))
    blocks: dict[str, dict] = catalog["blocks"]
    tabs: dict[str, dict] = catalog["tabs"]

    ensure_client_jar_layer()

    # Clean generated output dirs while never touching upstream textures/models/sounds/lang.
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    items_dir = MOD_DIR / "assets" / "mcwholidays" / "items"
    if items_dir.exists():
        shutil.rmtree(items_dir)

    # 1. Clean-room block declarations (334 blocks) + item model pointers (335 items).
    for name, info in sorted(blocks.items()):
        template, props, state_props, default_state = choose_template_and_states(name, info)
        decl: dict = {"template": template}
        if props:
            decl["properties"] = props
        if state_props:
            decl["state_properties"] = state_props
        if default_state:
            decl["default_state"] = default_state
        decl["item"] = True
        if info.get("no_col") and info["cls"] not in (
            "WebBlock", "SixDirectionalWeb", "TallGrassBlock", "DoublePlantBlock"
        ):
            decl["collision_shapes"] = {"properties": [], "values": {"": []}}
        cc.write_json(MOD_DIR / "data" / "mcwholidays" / "horizon" / "block" / f"{name}.json", decl)
        cc.write_item_definition(MOD_DIR, "mcwholidays", name)

    # 2. Clean-room standalone item declaration (`candy_cane`) + item model pointer.
    cc.write_json(
        MOD_DIR / "data" / "mcwholidays" / "horizon" / "item" / "candy_cane.json",
        {
            "template": "minecraft:cookie",
            "components": {
                "minecraft:food": {
                    "nutrition": CANDY_CANE_NUTRITION,
                    "saturation": CANDY_CANE_SATURATION,
                },
                "minecraft:consumable": {
                    "consume_seconds": CANDY_CANE_CONSUME_SECONDS,
                },
            },
        },
    )
    cc.write_item_definition(MOD_DIR, "mcwholidays", "candy_cane")

    # 3. Clean-room creative tab declarations (Halloween & Christmas).
    for tab_id, tab in tabs.items():
        cc.write_json(
            MOD_DIR / "data" / "mcwholidays" / "horizon" / "creative_tab" / f"{tab_id}.json",
            {
                "title": tab["title"],
                "icon": tab["icon"],
                "items": tab["items"],
            },
        )

    # 4. Normalize data/ recipes, loot tables, advancements, and minecraft tags from the jar.
    counts = {"recipe": 0, "loot_table": 0, "advancement": 0, "tag": 0}
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.endswith("/") or not name.endswith(".json"):
                continue
            if name.startswith("data/mcwholidays/recipe/"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, convert_recipe_26(obj))
                counts["recipe"] += 1
            elif name.startswith("data/mcwholidays/loot_table/"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, convert_loot_node(obj))
                counts["loot_table"] += 1
            elif name.startswith("data/mcwholidays/advancement/"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, convert_loot_node(obj))
                counts["advancement"] += 1
            elif name.startswith("data/minecraft/tags/"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                counts["tag"] += 1

    print(
        f"[ARR_USE_JAR] blocks={len(blocks)} items={len(blocks) + 1} "
        f"tabs={len(tabs)} data={counts} "
        f"(textures/models/blockstates/lang served via [[jar]])"
    )


if __name__ == "__main__":
    main()
