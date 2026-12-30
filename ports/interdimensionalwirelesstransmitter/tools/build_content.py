#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Interdimensional Wireless Transmitter from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT License, Ultramega)
Target: Horizon Nightly 26.4.1 (0342a42)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path(
    "/home/dawn/Desktop/atm10A server files/mods/interdimensionalwirelesstransmitter-neoforge-1.21.1-0.1.5.jar"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "interdimensionalwirelesstransmitter"

# Exact 16 blocks registered by Blocks.java (default/unprefixed is light_blue).
COLORS: list[tuple[str, str, str]] = [
    ("light_blue", "interdimensional_wireless_transmitter", "Interdimensional Wireless Transmitter"),
    ("white", "white_interdimensional_wireless_transmitter", "White Interdimensional Wireless Transmitter"),
    ("orange", "orange_interdimensional_wireless_transmitter", "Orange Interdimensional Wireless Transmitter"),
    ("magenta", "magenta_interdimensional_wireless_transmitter", "Magenta Interdimensional Wireless Transmitter"),
    ("yellow", "yellow_interdimensional_wireless_transmitter", "Yellow Interdimensional Wireless Transmitter"),
    ("lime", "lime_interdimensional_wireless_transmitter", "Lime Interdimensional Wireless Transmitter"),
    ("pink", "pink_interdimensional_wireless_transmitter", "Pink Interdimensional Wireless Transmitter"),
    ("gray", "gray_interdimensional_wireless_transmitter", "Gray Interdimensional Wireless Transmitter"),
    ("light_gray", "light_gray_interdimensional_wireless_transmitter", "Light Gray Interdimensional Wireless Transmitter"),
    ("cyan", "cyan_interdimensional_wireless_transmitter", "Cyan Interdimensional Wireless Transmitter"),
    ("purple", "purple_interdimensional_wireless_transmitter", "Purple Interdimensional Wireless Transmitter"),
    ("blue", "blue_interdimensional_wireless_transmitter", "Blue Interdimensional Wireless Transmitter"),
    ("brown", "brown_interdimensional_wireless_transmitter", "Brown Interdimensional Wireless Transmitter"),
    ("green", "green_interdimensional_wireless_transmitter", "Green Interdimensional Wireless Transmitter"),
    ("red", "red_interdimensional_wireless_transmitter", "Red Interdimensional Wireless Transmitter"),
    ("black", "black_interdimensional_wireless_transmitter", "Black Interdimensional Wireless Transmitter"),
]

# Exact VoxelShape boxes from InterdimensionalWirelessTransmitterBlock.class (converted px / 16.0).
DIRECTION_SHAPES: dict[str, list[list[float]]] = {
    "down": [[6 / 16, 0 / 16, 6 / 16, 10 / 16, 11 / 16, 10 / 16]],
    "up": [[6 / 16, 5 / 16, 6 / 16, 10 / 16, 16 / 16, 10 / 16]],
    "east": [[5 / 16, 6 / 16, 6 / 16, 16 / 16, 10 / 16, 10 / 16]],
    "west": [[0 / 16, 6 / 16, 6 / 16, 11 / 16, 10 / 16, 10 / 16]],
    "north": [[6 / 16, 6 / 16, 0 / 16, 10 / 16, 10 / 16, 11 / 16]],
    "south": [[6 / 16, 6 / 16, 5 / 16, 10 / 16, 10 / 16, 16 / 16]],
}


def ingredient_to_26_4_1(ing: object) -> object:
    """Convert a 1.21.1 recipe ingredient object to Horizon 26.4.1 string form."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            t = ing["tag"]
            return t if t.startswith("#") else f"#{t}"
    if isinstance(ing, list):
        return [ingredient_to_26_4_1(x) for x in ing]
    return ing


def convert_recipe_26_4_1(obj: dict) -> dict:
    """Normalize a 1.21.1 crafting recipe dict for Horizon 26.4.1."""
    out = cc.strip_neoforge_conditions(obj)
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: ingredient_to_26_4_1(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [ingredient_to_26_4_1(x) for x in out["ingredients"]]
    if "ingredient" in out:
        out["ingredient"] = ingredient_to_26_4_1(out["ingredient"])
    return out


def convert_condition_26_4_1(cond: dict) -> dict:
    """Convert a 1.21.1 loot condition object to Horizon 26.4.1 `{\"type\": ...}` form."""
    c = dict(cond)
    c.pop("neoforge:conditions", None)
    if "condition" in c and isinstance(c["condition"], str):
        cname = cc.LOOT_CONDITION_RENAMES.get(c["condition"], c["condition"])
        c.pop("condition")
        c["type"] = cname
    elif "type" in c and isinstance(c["type"], str):
        c["type"] = cc.LOOT_CONDITION_RENAMES.get(c["type"], c["type"])
    if "terms" in c and isinstance(c["terms"], list):
        c["terms"] = [convert_condition_26_4_1(t) for t in c["terms"] if isinstance(t, dict)]
    if "term" in c and isinstance(c["term"], dict):
        c["term"] = convert_condition_26_4_1(c["term"])
    return c


def convert_function_26_4_1(func: dict) -> dict:
    """Convert a 1.21.1 loot function object to Horizon 26.4.1 `{\"type\": ...}` form."""
    f = dict(func)
    f.pop("neoforge:conditions", None)
    if "function" in f and isinstance(f["function"], str):
        fname = f.pop("function")
        f["type"] = fname
    if "conditions" in f and isinstance(f["conditions"], list):
        conds = [convert_condition_26_4_1(c) for c in f.pop("conditions") if isinstance(c, dict)]
        if len(conds) == 1:
            f["condition"] = conds[0]
        elif len(conds) > 1:
            f["condition"] = {"type": "minecraft:all_of", "terms": conds}
    return f


def normalize_number(val: object) -> object:
    """Convert whole-number floats (e.g. 1.0) to ints for MC 26.4.1 schema compatibility."""
    if isinstance(val, float) and val.is_integer():
        return int(val)
    return val


def convert_advancement_26_4_1(obj: dict) -> dict:
    """Convert MC 1.21.1 advancement criteria to Horizon 26.4.1 schema (`recipe` -> `recipes`)."""
    out = dict(obj)
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        new_criteria = {}
        for k, v in criteria.items():
            if isinstance(v, dict):
                c = dict(v)
                if c.get("trigger") == "minecraft:recipe_unlocked" and isinstance(c.get("conditions"), dict):
                    conds = dict(c["conditions"])
                    if "recipe" in conds and "recipes" not in conds:
                        conds["recipes"] = conds.pop("recipe")
                    c["conditions"] = conds
                new_criteria[k] = c
            else:
                new_criteria[k] = v
        out["criteria"] = new_criteria
    return out


def convert_loot_26_4_1(table: dict) -> dict:
    """Convert a 1.21.1 block loot table JSON dict to Horizon 26.4.1 format."""
    out = dict(table)
    out.pop("neoforge:conditions", None)
    top_funcs = []
    if "functions" in out and isinstance(out["functions"], list):
        top_funcs = [convert_function_26_4_1(f) for f in out.pop("functions") if isinstance(f, dict)]
    new_pools = []
    for pool in out.get("pools", []):
        if not isinstance(pool, dict):
            continue
        p = dict(pool)
        p.pop("neoforge:conditions", None)
        if "rolls" in p:
            p["rolls"] = normalize_number(p["rolls"])
        if "bonus_rolls" in p:
            br = normalize_number(p["bonus_rolls"])
            if br == 0:
                p.pop("bonus_rolls", None)
            else:
                p["bonus_rolls"] = br
        if "conditions" in p and isinstance(p["conditions"], list):
            conds = [convert_condition_26_4_1(c) for c in p.pop("conditions") if isinstance(c, dict)]
            if len(conds) == 1:
                p["condition"] = conds[0]
            elif len(conds) > 1:
                p["condition"] = {"type": "minecraft:all_of", "terms": conds}
        if "entries" in p and isinstance(p["entries"], list):
            new_entries = []
            for entry in p["entries"]:
                if not isinstance(entry, dict):
                    continue
                e = dict(entry)
                e.pop("neoforge:conditions", None)
                if "conditions" in e and isinstance(e["conditions"], list):
                    conds = [convert_condition_26_4_1(c) for c in e.pop("conditions") if isinstance(c, dict)]
                    if len(conds) == 1:
                        e["condition"] = conds[0]
                    elif len(conds) > 1:
                        e["condition"] = {"type": "minecraft:all_of", "terms": conds}
                entry_funcs = list(top_funcs)
                if "functions" in e and isinstance(e["functions"], list):
                    entry_funcs.extend(
                        convert_function_26_4_1(f) for f in e.pop("functions") if isinstance(f, dict)
                    )
                if len(entry_funcs) == 1:
                    e["modifier"] = entry_funcs[0]
                elif len(entry_funcs) > 1:
                    e["modifier"] = {"type": "minecraft:sequence", "modifiers": entry_funcs}
                new_entries.append(e)
            p["entries"] = new_entries
        new_pools.append(p)
    out["pools"] = new_pools
    return out


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    optional_dir = PORT_DIR / "optional_data"
    clean_dir(MOD_DIR / "assets")
    clean_dir(MOD_DIR / "data")
    clean_dir(optional_dir)

    asset_count = cc.extract_assets(JAR_PATH, MOD_DIR, [NS])

    # Augment en_us.json with explicit names for every colored variant + creative tab title.
    en_us_path = MOD_DIR / "assets" / NS / "lang" / "en_us.json"
    en_us = json.loads(en_us_path.read_text(encoding="utf-8"))
    en_us[f"itemGroup.{NS}.main"] = "Interdimensional Wireless Transmitter"
    for _color, block_id, display_name in COLORS:
        en_us.setdefault(f"block.{NS}.{block_id}", display_name)
    cc.write_json(en_us_path, en_us)

    # Generate Horizon 26.4.1 item definitions (`assets/<ns>/items/<id>.json`).
    for _color, block_id, _display_name in COLORS:
        cc.write_item_definition(MOD_DIR, NS, block_id, f"{NS}:item/{block_id}")

    # Explicitly register all 18 block textures in the Minecraft block sprite atlas.
    atlas_sources = [
        {"type": "minecraft:single", "resource": f"{NS}:block/interdimensional_wireless_transmitter/base"},
        {"type": "minecraft:single", "resource": f"{NS}:block/interdimensional_wireless_transmitter/cutouts/inactive"},
    ]
    for color, _block_id, _display_name in COLORS:
        atlas_sources.append(
            {
                "type": "minecraft:single",
                "resource": f"{NS}:block/interdimensional_wireless_transmitter/cutouts/{color}",
            }
        )
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": atlas_sources},
    )

    data_counts = {
        "loot_table": 0,
        "recipe": 0,
        "optional_recipe": 0,
        "tags": 0,
        "advancement": 0,
        "horizon_block": 0,
    }
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.endswith("/"):
                continue
            if name.startswith(f"data/{NS}/loot_table/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, convert_loot_26_4_1(obj))
                data_counts["loot_table"] += 1
            elif name.startswith(f"data/{NS}/recipe/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                converted = convert_recipe_26_4_1(obj)
                # Main crafting recipe requires `refinedstorage:wireless_transmitter`.
                # Keep it out of active `mod/data/` so standalone runs log zero invalid data files;
                # `Hooks::data_pack_files` emits it dynamically whenever `refinedstorage` is loaded.
                if name == f"data/{NS}/recipe/interdimensional_wireless_transmitter.json":
                    cc.write_json(
                        optional_dir / "refinedstorage" / "recipe" / "interdimensional_wireless_transmitter.json",
                        converted,
                    )
                    data_counts["optional_recipe"] += 1
                else:
                    cc.write_json(MOD_DIR / name, converted)
                    data_counts["recipe"] += 1
            elif name.startswith(f"data/{NS}/tags/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                data_counts["tags"] += 1
            elif name.startswith(f"data/{NS}/advancement/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                obj = convert_advancement_26_4_1(obj)
                # When `refinedstorage:wireless` is absent, make this a valid standalone root advancement
                # with a required visible `display.background` (Horizon 26.4.1 enforces this).
                if obj.get("parent") == "refinedstorage:wireless":
                    cc.write_json(
                        optional_dir / "refinedstorage" / "advancement" / "interdimensional_wireless_transmitter.json",
                        obj,
                    )
                    obj.pop("parent", None)
                    display = obj.setdefault("display", {})
                    display["background"] = "minecraft:textures/block/light_blue_concrete.png"
                    display.setdefault("show_toast", True)
                    display.setdefault("announce_to_chat", True)
                    display.setdefault("hidden", False)
                cc.write_json(MOD_DIR / name, obj)
                data_counts["advancement"] += 1
            elif name == "data/minecraft/tags/block/mineable/pickaxe.json":
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                data_counts["tags"] += 1

    # Emit standard common dye tags (`c:dyes/<color>`) with `replace: false` so coloring recipes work standalone.
    for color, _block_id, _display_name in COLORS:
        cc.write_json(
            MOD_DIR / "data" / "c" / "tags" / "item" / "dyes" / f"{color}.json",
            {"replace": False, "values": [f"minecraft:{color}_dye"]},
        )
        data_counts["tags"] += 1

    # Declare all 16 blocks for Horizon 26.4.1 with exact RS BlockConstants & VoxelShapes.
    # RS BlockConstants.PROPERTIES: strength(2.0f, 6.0f), sound(SoundType.STONE).
    # Note: Horizon requires real block IDs for `sounds` ("minecraft:stone" is a real block ID).
    for _color, block_id, _display_name in COLORS:
        block_decl = {
            "template": "minecraft:stone",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
                "occludes": False,
            },
            "state_properties": {
                "active": {"type": "boolean"},
                "direction": {
                    "type": "enum",
                    "values": ["down", "up", "north", "south", "west", "east"],
                },
            },
            "default_state": {
                "active": "false",
                "direction": "down",
            },
            "shapes": {
                "properties": ["direction"],
                "values": DIRECTION_SHAPES,
                "default": DIRECTION_SHAPES["down"],
            },
        }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", block_decl)
        data_counts["horizon_block"] += 1

    # Creative tab containing all 16 transmitter variants.
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "main.json",
        {
            "title": f"itemGroup.{NS}.main",
            "icon": f"{NS}:interdimensional_wireless_transmitter",
            "items": [f"{NS}:{block_id}" for _c, block_id, _n in COLORS],
        },
    )

    # Preserve MIT attribution inside the packaged `.hmod` (`PERMISSIVE_EXTRACT`).
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    port_notice = PORT_DIR / "NOTICE"
    if port_notice.exists():
        shutil.copy2(port_notice, MOD_DIR / "NOTICE")
        licenses.append("mod/NOTICE")
    print(
        f"[PERMISSIVE_EXTRACT] assets={asset_count} items={len(COLORS)} "
        f"atlas={len(atlas_sources)} data={data_counts} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
