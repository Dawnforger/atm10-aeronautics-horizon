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
import struct
import sys
import zipfile
import zlib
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


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def write_cleanroom_ornaments_placeholder() -> None:
    """Write a clean-room 16x16 RGBA placeholder for `mcwholidays:block/ornaments`.

    Upstream's 4 `block/parent/ornament_*garland*` parent models reference a stale
    `mcwholidays:block/ornaments` texture that does not exist anywhere in the jar.
    All 32 child ornament garland models override keys `1` and `particle` with their
    actual jar textures (`blue_ornaments`, `golden_ornaments`, `red_ornaments`,
    `silver_ornaments`, `spruce_leaves`, `snowy_spruce_leaves`). Writing this clean-room
    synthesized PNG eliminates missing-texture warnings for the 4 parent templates
    without copying any upstream bytes.
    """
    w, h = 16, 16
    rows = bytearray()
    for y in range(h):
        rows.append(0)  # filter type None
        for x in range(w):
            dx = x - 7.5
            dy = y - 7.5
            d2 = dx * dx + dy * dy
            if d2 <= 22.0:
                # Festive red bauble with simple specular highlight
                if (x in (5, 6)) and (y in (5, 6)):
                    rows.extend((255, 220, 220, 255))
                elif (x + y) % 5 == 0:
                    rows.extend((235, 195, 70, 255))
                else:
                    rows.extend((195, 38, 38, 255))
            elif y in (1, 2) and 6 <= x <= 9:
                rows.extend((215, 180, 65, 255))
            else:
                rows.extend((0, 0, 0, 0))
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", zlib.compress(bytes(rows))) + _png_chunk(b"IEND", b"")
    dest = MOD_DIR / "assets" / "mcwholidays" / "textures" / "block" / "ornaments.png"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(png)


def convert_loot_condition_26(cond: object) -> object:
    """Convert a 1.21.1 loot condition object to Horizon 26.4.1 schema."""
    if not isinstance(cond, dict):
        return cond
    cname = cond.get("condition")
    if isinstance(cname, str):
        if cname in ("minecraft:block_state_property", "block_state_property"):
            out: dict = {"type": "minecraft:match_block"}
            if "block" in cond:
                out["blocks"] = cond["block"]
            elif "blocks" in cond:
                out["blocks"] = cond["blocks"]
            if "properties" in cond:
                out["state"] = cond["properties"]
            elif "state" in cond:
                out["state"] = cond["state"]
            return out
        if cname == "minecraft:inverted":
            term = cond.get("term")
            if (
                isinstance(term, dict)
                and term.get("condition") == "minecraft:match_tool"
                and "silk_touch" in json.dumps(term)
            ):
                return {"type": "minecraft:inverted", "term": "minecraft:tool/can_silk_touch"}
            return {"type": "minecraft:inverted", "term": convert_loot_condition_26(term)}
        out = {"type": cname}
        for k, v in cond.items():
            if k in ("condition", "neoforge:conditions", "forge:conditions"):
                continue
            out[k] = v
        return out
    return cond


def convert_loot_modifier_26(func: object) -> object:
    """Convert a 1.21.1 loot item function object to Horizon 26.4.1 modifier schema."""
    if not isinstance(func, dict):
        return func
    fname = func.get("function")
    if isinstance(fname, str):
        out: dict = {"type": fname}
        for k, v in func.items():
            if k in ("function", "add", "neoforge:conditions", "forge:conditions"):
                continue
            if k == "count" and isinstance(v, float) and v.is_integer():
                out[k] = int(v)
            else:
                out[k] = v
        return out
    return func


def convert_loot_entry_26(entry: object) -> object:
    """Convert a 1.21.1 loot entry (recursing into alternatives/children) to Horizon 26.4.1."""
    if not isinstance(entry, dict):
        return entry
    out: dict = {}
    for k, v in entry.items():
        if k in ("neoforge:conditions", "forge:conditions"):
            continue
        if k == "conditions" and isinstance(v, list):
            if len(v) == 1:
                out["condition"] = convert_loot_condition_26(v[0])
            elif len(v) > 1:
                out["condition"] = {"type": "minecraft:all_of", "terms": [convert_loot_condition_26(c) for c in v]}
        elif k == "functions" and isinstance(v, list):
            mods = [convert_loot_modifier_26(f) for f in v]
            out["modifier"] = mods[0] if len(mods) == 1 else mods
        elif k == "children" and isinstance(v, list):
            out["children"] = [convert_loot_entry_26(c) for c in v]
        else:
            out[k] = v
    return out


def convert_loot_table_26(obj: dict) -> dict:
    """Normalize a 1.21.1 loot table to Horizon 26.4.1 schema."""
    out: dict = {}
    for k, v in obj.items():
        if k in ("neoforge:conditions", "forge:conditions"):
            continue
        if k == "pools" and isinstance(v, list):
            pools = []
            for p in v:
                if not isinstance(p, dict):
                    continue
                np: dict = {}
                for pk, pv in p.items():
                    if pk in ("bonus_rolls", "neoforge:conditions", "forge:conditions"):
                        continue
                    if pk == "rolls":
                        np["rolls"] = int(pv) if isinstance(pv, float) and pv.is_integer() else pv
                    elif pk == "conditions" and isinstance(pv, list):
                        if len(pv) == 1:
                            np["condition"] = convert_loot_condition_26(pv[0])
                        elif len(pv) > 1:
                            np["condition"] = {"type": "minecraft:all_of", "terms": [convert_loot_condition_26(c) for c in pv]}
                    elif pk == "entries" and isinstance(pv, list):
                        np["entries"] = [convert_loot_entry_26(e) for e in pv]
                    else:
                        np[pk] = pv
                pools.append(np)
            out["pools"] = pools
        elif k == "random_sequence" and v == "minecraft:blocks/snow":
            out[k] = "mcwholidays:blocks/unmeltable_snow"
        else:
            out[k] = v
    return out


def convert_advancement_26(obj: dict) -> dict:
    """Normalize a 1.21.1 recipe advancement to Horizon 26.4.1 schema.

    - `criteria.*.conditions.items[i].items`: single-element list -> flat string.
    - `criteria.*.conditions.recipe`: singular key -> plural `recipes`.
    """
    out = cc.strip_neoforge_conditions(obj)
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        new_crit: dict = {}
        for cname, cval in criteria.items():
            if not isinstance(cval, dict):
                new_crit[cname] = cval
                continue
            nc = dict(cval)
            cond = nc.get("conditions")
            if isinstance(cond, dict):
                ncond = dict(cond)
                if "recipe" in ncond and "recipes" not in ncond:
                    ncond["recipes"] = ncond.pop("recipe")
                items = ncond.get("items")
                if isinstance(items, list):
                    nitems = []
                    for it in items:
                        if isinstance(it, dict):
                            nit = dict(it)
                            inner = nit.get("items")
                            if isinstance(inner, list) and len(inner) == 1 and isinstance(inner[0], str):
                                nit["items"] = inner[0]
                            nitems.append(nit)
                        else:
                            nitems.append(it)
                    ncond["items"] = nitems
                nc["conditions"] = ncond
            new_crit[cname] = nc
        out["criteria"] = new_crit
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
    write_cleanroom_ornaments_placeholder()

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
                cc.write_json(MOD_DIR / name, convert_loot_table_26(obj))
                counts["loot_table"] += 1
            elif name.startswith("data/mcwholidays/advancement/"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, convert_advancement_26(obj))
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
