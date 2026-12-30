#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Create Propulsion: Simulated from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT License).
Never emits shared compat namespaces or foreign mod namespaces (ad_astra, create, sable).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/createpropulsion-1.1.5.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MOD_NS = "createpropulsion"
ASSET_POLICY = "PERMISSIVE_EXTRACT"

# Direction sets used in Horizon block state_properties
DIRS_6 = ["down", "east", "north", "south", "up", "west"]
DIRS_4 = ["east", "north", "south", "west"]
AXES_3 = ["x", "y", "z"]
AXES_2 = ["x", "z"]
TANK_SHAPES = ["plain", "window", "window_ne", "window_nw", "window_se", "window_sw"]
VESSEL_SHAPES = [
    "plain",
    "window",
    "window_bottom",
    "window_bottom_single",
    "window_middle",
    "window_middle_single",
    "window_single",
    "window_top",
    "window_top_single",
]


def prop_enum(values: list[str]) -> dict:
    return {"type": "enum", "values": values}


def prop_bool() -> dict:
    return {"type": "boolean"}


# All 30 registered blocks from PropulsionBlocks.java.
# NOTE: `sounds` MUST be a real vanilla block ID (never "minecraft:iron_block" or "minecraft:oak_planks").
BLOCKS: list[dict] = [
    # Thrusters
    {
        "id": "thruster",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:copper_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_6), "multi": prop_bool()},
        "default_state": {"facing": "north", "multi": False},
    },
    {
        "id": "creative_thruster",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:amethyst_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_6), "multi": prop_bool()},
        "default_state": {"facing": "north", "multi": False},
    },
    {
        "id": "ion_thruster",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_6), "multi": prop_bool()},
        "default_state": {"facing": "north", "multi": False},
    },
    {
        "id": "vector_thruster",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "north"},
    },
    {
        "id": "liquid_vector_thruster",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:copper_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "north"},
    },
    {
        "id": "solid_fuel_thruster",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:copper_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "north"},
    },
    {
        "id": "creative_vector_thruster",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:amethyst_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "north"},
    },
    # Redstone & Kinetic Control
    {
        "id": "redstone_converter",
        "template": "minecraft:iron_block",
        "hardness": 1.75,
        "resistance": 3.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_4), "powered": prop_bool()},
        "default_state": {"facing": "north", "powered": False},
    },
    {
        "id": "redstone_transmission",
        "template": "minecraft:iron_block",
        "hardness": 3.5,
        "resistance": 3.0,
        "sounds": "minecraft:oak_planks",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"axis": prop_enum(AXES_3), "facing": prop_enum(DIRS_4)},
        "default_state": {"axis": "y", "facing": "north"},
    },
    # Heat & Engines
    {
        "id": "solid_burner",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_4), "lit": prop_bool()},
        "default_state": {"facing": "north", "lit": False},
    },
    {
        "id": "liquid_burner",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:copper_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_4)},
        "default_state": {"facing": "north"},
    },
    {
        "id": "stirling_engine",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:copper_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_4)},
        "default_state": {"facing": "north"},
    },
    # Tilt Adapters
    {
        "id": "tilt_adapter",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {
            "axis": prop_enum(AXES_3),
            "axis_along_first": prop_bool(),
            "facing": prop_enum(DIRS_6),
        },
        "default_state": {"axis": "z", "axis_along_first": False, "facing": "north"},
    },
    {
        "id": "advanced_tilt_adapter",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {
            "axis": prop_enum(AXES_3),
            "axis_along_first": prop_bool(),
            "facing": prop_enum(DIRS_6),
        },
        "default_state": {"axis": "z", "axis_along_first": False, "facing": "north"},
    },
    # Wings
    {
        "id": "wing",
        "template": "minecraft:iron_block",
        "hardness": 1.5,
        "resistance": 3.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": False,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "down"},
    },
    {
        "id": "tempered_wing",
        "template": "minecraft:iron_block",
        "hardness": 1.5,
        "resistance": 3.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": False,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "down"},
    },
    {
        "id": "copycat_wing",
        "template": "minecraft:iron_block",
        "hardness": 1.5,
        "resistance": 3.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": False,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "down"},
    },
    {
        "id": "copycat_wing_8",
        "template": "minecraft:iron_block",
        "hardness": 1.5,
        "resistance": 3.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": False,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "down"},
    },
    {
        "id": "copycat_wing_12",
        "template": "minecraft:iron_block",
        "hardness": 1.5,
        "resistance": 3.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": False,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "down"},
    },
    # Platinum Ores, Blocks & Casing
    {
        "id": "platinum_ore",
        "template": "minecraft:iron_ore",
        "hardness": 3.0,
        "resistance": 3.0,
        "sounds": "minecraft:stone",
        "occludes": True,
        "requires_tool": True,
    },
    {
        "id": "deepslate_platinum_ore",
        "template": "minecraft:deepslate_iron_ore",
        "hardness": 4.5,
        "resistance": 3.0,
        "sounds": "minecraft:deepslate",
        "occludes": True,
        "requires_tool": True,
    },
    {
        "id": "platinum_block",
        "template": "minecraft:iron_block",
        "hardness": 5.0,
        "resistance": 6.0,
        "sounds": "minecraft:iron_block",
        "occludes": True,
        "requires_tool": True,
    },
    {
        "id": "raw_platinum_block",
        "template": "minecraft:raw_iron_block",
        "hardness": 5.0,
        "resistance": 6.0,
        "sounds": "minecraft:stone",
        "occludes": True,
        "requires_tool": True,
    },
    {
        "id": "platinum_casing",
        "template": "minecraft:iron_block",
        "hardness": 5.0,
        "resistance": 6.0,
        "sounds": "minecraft:iron_block",
        "occludes": True,
        "requires_tool": True,
    },
    # Platinum Tanks, Vessels & Coral Generator
    {
        "id": "platinum_fluid_tank",
        "template": "minecraft:iron_block",
        "hardness": 5.5,
        "resistance": 4.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {
            "bottom": prop_bool(),
            "shape": prop_enum(TANK_SHAPES),
            "top": prop_bool(),
        },
        "default_state": {"bottom": True, "shape": "plain", "top": True},
    },
    {
        "id": "platinum_fluid_vessel",
        "template": "minecraft:iron_block",
        "hardness": 5.5,
        "resistance": 4.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {
            "axis": prop_enum(AXES_2),
            "negative": prop_bool(),
            "positive": prop_bool(),
            "shape": prop_enum(VESSEL_SHAPES),
        },
        "default_state": {"axis": "x", "negative": False, "positive": False, "shape": "plain"},
    },
    {
        "id": "coral_generator",
        "template": "minecraft:iron_block",
        "hardness": 5.5,
        "resistance": 4.0,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"facing": prop_enum(DIRS_6)},
        "default_state": {"facing": "north"},
    },
    # Cables
    {
        "id": "cable",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 2.75,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {d: prop_bool() for d in DIRS_6},
        "default_state": {d: False for d in DIRS_6},
    },
    {
        "id": "cable_hub",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:iron_block",
        "occludes": True,
        "requires_tool": True,
    },
    {
        "id": "cable_relay",
        "template": "minecraft:iron_block",
        "hardness": 2.5,
        "resistance": 3.5,
        "sounds": "minecraft:iron_block",
        "occludes": False,
        "requires_tool": True,
        "state_properties": {"powered": prop_bool()},
        "default_state": {"powered": False},
    },
]

# Standalone non-block items from PropulsionItems.java, ModItems.java, CableSpoolItem.java.
ITEMS: list[dict] = [
    {"id": "pine_resin", "template": "minecraft:coal"},
    {"id": "turpentine_bucket", "template": "minecraft:lava_bucket", "max_stack_size": 1},
    {"id": "coral_bucket", "template": "minecraft:water_bucket", "max_stack_size": 1},
    {"id": "oxidizer_bucket", "template": "minecraft:water_bucket", "max_stack_size": 1},
    {"id": "platinum_ingot", "template": "minecraft:iron_ingot"},
    {"id": "platinum_nugget", "template": "minecraft:iron_nugget"},
    {"id": "platinum_sheet", "template": "minecraft:paper"},
    {"id": "raw_platinum", "template": "minecraft:raw_iron"},
    {"id": "cable_spool", "template": "minecraft:stick", "max_stack_size": 1},
    {"id": "assembler_stick", "template": "minecraft:stick", "max_stack_size": 1},
    {"id": "auto_glue", "template": "minecraft:slime_ball", "max_stack_size": 1},
    {"id": "contraption_remover", "template": "minecraft:stick", "max_stack_size": 1},
    {"id": "glued_contraption_cloner", "template": "minecraft:paper", "max_stack_size": 1},
    {"id": "glued_contraption_mover", "template": "minecraft:paper", "max_stack_size": 1},
]

VALID_ITEM_IDS = {f"{MOD_NS}:{b['id']}" for b in BLOCKS} | {f"{MOD_NS}:{i['id']}" for i in ITEMS}


def normalize_ingredient(ing: object) -> object:
    """Convert 1.21.1 recipe ingredient objects (`{"item": id}` / `{"tag": id}`) to 26.4.1 string form."""
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            t = ing["tag"]
            return t if t.startswith("#") else f"#{t}"
    if isinstance(ing, list):
        return [normalize_ingredient(x) for x in ing]
    return ing


def normalize_recipe_26(obj: dict) -> dict:
    """Normalize a 1.21.1 vanilla recipe dict to Horizon 26.4.1 format."""
    out = dict(obj)
    if "ingredient" in out:
        out["ingredient"] = normalize_ingredient(out["ingredient"])
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [normalize_ingredient(x) for x in out["ingredients"]]
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: normalize_ingredient(v) for k, v in out["key"].items()}
    return out


def recipe_refs_supported(obj: dict) -> bool:
    """Return True if all explicit item references in a vanilla-type recipe belong to minecraft or createpropulsion."""
    rtype = obj.get("type", "")
    if not rtype.startswith("minecraft:"):
        return False

    def check_id(val: str) -> bool:
        if val.startswith("#"):
            return True
        ns = val.split(":", 1)[0] if ":" in val else "minecraft"
        if ns == "minecraft":
            return True
        if ns == MOD_NS:
            return val in VALID_ITEM_IDS
        return False

    def walk(node: object) -> bool:
        if isinstance(node, dict):
            for k, v in node.items():
                if k in ("item", "id") and isinstance(v, str):
                    if not check_id(v):
                        return False
                elif not walk(v):
                    return False
        elif isinstance(node, list):
            return all(walk(x) for x in node)
        return True

    return walk(obj)


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def is_silk_touch_predicate(cond: dict) -> bool:
    """Return True if a 1.21.1 loot condition matches silk touch enchantment."""
    if cond.get("condition") != "minecraft:match_tool":
        return False
    ench = (
        cond.get("predicate", {})
        .get("predicates", {})
        .get("minecraft:enchantments", [])
    )
    return (
        isinstance(ench, list)
        and len(ench) == 1
        and isinstance(ench[0], dict)
        and ench[0].get("enchantments") == "minecraft:silk_touch"
    )


def convert_loot_condition_26(cond: object) -> object:
    """Convert a 1.21.1 loot condition dict to MC 26.4.1 schema."""
    if not isinstance(cond, dict):
        return cond
    if is_silk_touch_predicate(cond):
        return "minecraft:tool/can_silk_touch"
    if isinstance(cond.get("condition"), dict):
        sub = dict(cond["condition"])
        if sub.get("type") == "minecraft:block_state_property":
            sub["type"] = "minecraft:match_block"
        return sub
    cname = cond.get("condition")
    if isinstance(cname, str):
        cname = "minecraft:match_block" if cname == "minecraft:block_state_property" else cname
        out: dict = {"type": cname}
        for k, v in cond.items():
            if k in ("condition", "neoforge:conditions"):
                continue
            if k in ("terms",) and isinstance(v, list):
                out[k] = [convert_loot_condition_26(t) for t in v]
            elif k == "term" and isinstance(v, dict):
                out[k] = convert_loot_condition_26(v)
            else:
                out[k] = v
        return out
    return cond


def convert_loot_function_26(fn: object) -> object:
    """Convert a 1.21.1 loot entry function dict to MC 26.4.1 modifier dict."""
    if not isinstance(fn, dict):
        return fn
    fname = fn.get("function")
    if not isinstance(fname, str):
        return fn
    out: dict = {"type": fname}
    for k, v in fn.items():
        if k in ("function", "conditions", "neoforge:conditions"):
            continue
        out[k] = v
    conds = fn.get("conditions")
    if isinstance(conds, list) and conds:
        out["condition"] = (
            convert_loot_condition_26(conds[0])
            if len(conds) == 1
            else {"type": "minecraft:all_of", "terms": [convert_loot_condition_26(c) for c in conds]}
        )
    return out


def convert_loot_entry_26(entry: object) -> object:
    """Convert a 1.21.1 loot entry dict recursively to MC 26.4.1 schema."""
    if not isinstance(entry, dict):
        return entry
    out: dict = {}
    for k, v in entry.items():
        if k in ("neoforge:conditions", "conditions", "functions"):
            continue
        if k == "children" and isinstance(v, list):
            out["children"] = [convert_loot_entry_26(c) for c in v]
        else:
            out[k] = v
    conds = entry.get("conditions")
    if isinstance(conds, list) and conds:
        out["condition"] = (
            convert_loot_condition_26(conds[0])
            if len(conds) == 1
            else {"type": "minecraft:all_of", "terms": [convert_loot_condition_26(c) for c in conds]}
        )
    funcs = entry.get("functions")
    if isinstance(funcs, list) and funcs:
        out["modifier"] = [convert_loot_function_26(f) for f in funcs]
    return out


def convert_loot_table_26(table: dict) -> dict:
    """Convert a 1.21.1 loot table JSON dict to exact MC 26.4.1 format."""
    out: dict = {}
    for k, v in table.items():
        if k in ("neoforge:conditions", "pools"):
            continue
        out[k] = v
    new_pools = []
    for pool in table.get("pools", []):
        if not isinstance(pool, dict):
            continue
        p: dict = {}
        rolls = pool.get("rolls", 1)
        if isinstance(rolls, float) and rolls.is_integer():
            rolls = int(rolls)
        p["rolls"] = rolls
        conds = pool.get("conditions")
        if isinstance(conds, list) and conds:
            p["condition"] = (
                convert_loot_condition_26(conds[0])
                if len(conds) == 1
                else {"type": "minecraft:all_of", "terms": [convert_loot_condition_26(c) for c in conds]}
            )
        p["entries"] = [convert_loot_entry_26(e) for e in pool.get("entries", [])]
        new_pools.append(p)
    out["pools"] = new_pools
    return out


def convert_ore_configured_feature_26(obj: dict) -> dict:
    """Convert a 1.21.1 worldgen/configured_feature ore JSON to MC 26.4.1 worldgen/feature format."""
    ftype = obj.get("type", "minecraft:ore")
    cfg = obj.get("config", {})
    if not isinstance(cfg, dict):
        return obj
    out: dict = {"type": ftype}
    for k, v in cfg.items():
        if k == "targets" and isinstance(v, list):
            new_targets = []
            for t in v:
                if not isinstance(t, dict):
                    continue
                nt = dict(t)
                st = nt.get("state")
                if isinstance(st, dict) and "Name" in st and len(st) == 1:
                    nt["state"] = st["Name"]
                new_targets.append(nt)
            out["targets"] = new_targets
        else:
            out[k] = v
    return out


def extract_mod_data() -> dict[str, int]:
    """Extract and normalize data/createpropulsion/ (plus c convention tags only)."""
    counts = {
        "recipes_kept": 0,
        "recipes_skipped_external": 0,
        "recipes_skipped_cond": 0,
        "loot_tables": 0,
        "worldgen": 0,
        "fuels": 0,
        "other": 0,
    }
    avail = {"minecraft", MOD_NS}

    with zipfile.ZipFile(JAR_PATH) as z:
        names = set(z.namelist())
        loot_canonical = {
            n.split("/", 3)[3]
            for n in names
            if n.startswith(f"data/{MOD_NS}/loot_table/") and n.endswith(".json")
        }

        for name in sorted(names):
            if not name.startswith("data/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns != MOD_NS:
                continue
            if folder == "neoforge":
                # Biome modifiers are NeoForge-only JSONs; Horizon ignores/rejects unknown neoforge loader types.
                continue
            if folder == "tags" and len(parts) >= 4 and parts[3] == "items":
                # Legacy plural tags/items/*.json reference unimplemented blades/lenses.
                continue

            raw = z.read(name)
            rel_rest = "/".join(parts[3:])

            if folder == "loot_tables":
                # Skip legacy plural duplicates and the obsolete propeller.json
                if rel_rest in loot_canonical or rel_rest == "blocks/propeller.json":
                    continue
                folder = "loot_table"

            if folder == "worldgen" and rel_rest.startswith("configured_feature/"):
                # MC 26.3/26.4.1 reads worldgen/feature/ with flattened config & state strings.
                rel_rest = "feature/" + rel_rest.split("/", 1)[1]

            out_path = MOD_DIR / "data" / MOD_NS / folder / rel_rest

            if name.endswith(".json"):
                obj = json.loads(raw.decode("utf-8-sig"))
                if isinstance(obj, dict):
                    if not cc.should_keep_neoforge_conditions(obj, avail):
                        if folder == "recipe":
                            counts["recipes_skipped_cond"] += 1
                        continue
                    obj = cc.strip_neoforge_conditions(obj)
                    if folder == "recipe":
                        if not recipe_refs_supported(obj):
                            counts["recipes_skipped_external"] += 1
                            continue
                        obj = normalize_recipe_26(obj)
                        counts["recipes_kept"] += 1
                    elif folder == "loot_table":
                        obj = convert_loot_table_26(obj)
                        counts["loot_tables"] += 1
                    elif folder == "worldgen":
                        if rel_rest.startswith("feature/"):
                            obj = convert_ore_configured_feature_26(obj)
                        counts["worldgen"] += 1
                    elif folder in ("thruster_fuels", "solid_thruster_fuels", "coral_generator_fuels"):
                        counts["fuels"] += 1
                    else:
                        counts["other"] += 1
                cc.write_json(out_path, obj)
            else:
                out_path.parent.mkdir(parents=True, exist_ok=True)
                out_path.write_bytes(raw)
                counts["other"] += 1

    return counts


def write_horizon_declarations() -> None:
    """Write Horizon 26.4.1 block, item, creative tab, and item-model definitions."""
    # Blocks
    for b in BLOCKS:
        bid = b["id"]
        decl: dict = {
            "template": b["template"],
            "item": True,
            "properties": {
                "hardness": b["hardness"],
                "explosion_resistance": b["resistance"],
                "sounds": b["sounds"],
                "requires_tool": b["requires_tool"],
                "occludes": b["occludes"],
            },
        }
        if "state_properties" in b:
            decl["state_properties"] = b["state_properties"]
            decl["default_state"] = {
                k: ("true" if v is True else "false" if v is False else str(v))
                for k, v in b["default_state"].items()
            }
        cc.write_json(MOD_DIR / "data" / MOD_NS / "horizon" / "block" / f"{bid}.json", decl)
        cc.write_item_definition(MOD_DIR, MOD_NS, bid, f"{MOD_NS}:item/{bid}")

    # Standalone items
    for it in ITEMS:
        iid = it["id"]
        decl = {"template": it["template"]}
        if "max_stack_size" in it:
            decl["max_stack_size"] = it["max_stack_size"]
        cc.write_json(MOD_DIR / "data" / MOD_NS / "horizon" / "item" / f"{iid}.json", decl)
        cc.write_item_definition(MOD_DIR, MOD_NS, iid, f"{MOD_NS}:item/{iid}")

    # Creative tab
    tab_items = [f"{MOD_NS}:{b['id']}" for b in BLOCKS] + [f"{MOD_NS}:{i['id']}" for i in ITEMS]
    cc.write_json(
        MOD_DIR / "data" / MOD_NS / "horizon" / "creative_tab" / f"{MOD_NS}.json",
        {
            "title": "itemGroup.createpropulsion.base",
            "icon": f"{MOD_NS}:thruster",
            "items": tab_items,
        },
    )


def write_lang_supplement() -> None:
    """Ensure creative tab title and command feedback keys exist in en_us.json."""
    lang_path = MOD_DIR / "assets" / MOD_NS / "lang" / "en_us.json"
    if not lang_path.exists():
        return
    lang = json.loads(lang_path.read_text(encoding="utf-8-sig"))
    lang.setdefault("itemGroup.createpropulsion.base", "Create Propulsion: Simulated")
    cc.write_json(lang_path, lang)


# Remap external create:block/* texture references to bundled createpropulsion: or vanilla minecraft:
# textures so models render cleanly standalone in Horizon without Create installed.
CREATE_TEXTURE_FALLBACKS = {
    "create:block/copycat_base": "createpropulsion:block/wing",
    "create:block/axis": "minecraft:block/spruce_log",
    "create:block/axis_top": "minecraft:block/spruce_log_top",
    "create:block/cogwheel_axis": "minecraft:block/spruce_log",
    "create:block/brass_casing": "createpropulsion:block/transmission",
    "create:block/industrial_iron_block": "createpropulsion:block/platinum_casing",
    '"block/cable"': '"createpropulsion:block/cable"',
}


OBSOLETE_ITEM_MODELS = {
    "assembly_gauge.json",
    "fluid_lens.json",
    "focus_lens.json",
    "invisibility_lens.json",
    "optical_lens.json",
    "unfinished_lens.json",
}


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write a minimal RGBA PNG using only stdlib zlib + struct."""
    import struct
    import zlib

    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for x in range(width):
            raw.extend(pixels[y * width + x])

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw))) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def ensure_missing_item_textures() -> int:
    """Generate a clean-room 16x16 cable spool texture (absent from the upstream 1.1.5 jar)."""
    tex_path = MOD_DIR / "assets" / MOD_NS / "textures" / "item" / "cable_spool.png"
    if tex_path.exists():
        return 0
    tr = (0, 0, 0, 0)
    rim = (120, 126, 136, 255)
    rim_hi = (168, 174, 184, 255)
    rim_sh = (72, 76, 84, 255)
    wire = (196, 112, 58, 255)
    wire_hi = (228, 152, 92, 255)
    wire_sh = (138, 72, 34, 255)
    hub = (42, 46, 52, 255)
    pixels = [tr] * (16 * 16)
    for y in range(16):
        for x in range(16):
            if y in (3, 4, 11, 12) and 3 <= x <= 12:
                c = rim_hi if y in (3, 11) and x < 10 else (rim_sh if x == 12 else rim)
                pixels[y * 16 + x] = c
            elif 5 <= y <= 10 and 4 <= x <= 11:
                if x in (4, 11):
                    pixels[y * 16 + x] = wire_sh
                elif y in (5, 7, 9):
                    pixels[y * 16 + x] = wire_hi if x < 9 else wire
                else:
                    pixels[y * 16 + x] = wire
            elif y in (2, 13) and 5 <= x <= 10:
                pixels[y * 16 + x] = rim_sh
            if 6 <= y <= 9 and 7 <= x <= 8:
                pixels[y * 16 + x] = hub
    write_png_rgba(tex_path, 16, 16, pixels)
    return 1


def normalize_extracted_assets() -> dict[str, int]:
    """Drop non-plain paths and obsolete item models, strip UTF-8 BOMs, and remap create:* texture refs."""
    import re

    boms_stripped = 0
    tex_remapped = 0
    non_plain_removed = 0
    obsolete_removed = 0
    assets_root = MOD_DIR / "assets" / MOD_NS
    if not assets_root.exists():
        return {"boms_stripped": 0, "tex_remapped": 0, "non_plain_removed": 0, "obsolete_removed": 0}
    for path in sorted(assets_root.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(MOD_DIR).as_posix()
        if not re.fullmatch(r"[a-z0-9_./-]+", rel):
            path.unlink()
            non_plain_removed += 1
            continue
        if rel.startswith(f"assets/{MOD_NS}/models/item/") and path.name in OBSOLETE_ITEM_MODELS:
            path.unlink()
            obsolete_removed += 1
            continue
        if path.suffix != ".json":
            continue
        raw = path.read_bytes()
        had_bom = raw.startswith(b"\xef\xbb\xbf")
        if had_bom:
            raw = raw[3:]
            boms_stripped += 1
        text = raw.decode("utf-8")
        changed = had_bom
        if "models/" in str(path):
            for src, dst in CREATE_TEXTURE_FALLBACKS.items():
                if src in text:
                    tex_remapped += text.count(src)
                    text = text.replace(src, dst)
                    changed = True
        if changed:
            path.write_text(text, encoding="utf-8")
    tex_added = ensure_missing_item_textures()
    return {
        "boms_stripped": boms_stripped,
        "tex_remapped": tex_remapped,
        "non_plain_removed": non_plain_removed,
        "obsolete_removed": obsolete_removed,
        "tex_added": tex_added,
    }


def ensure_block_loot_tables() -> int:
    """Emit standard self-drop loot tables for any registered block lacking one in the source jar."""
    added = 0
    lt_dir = MOD_DIR / "data" / MOD_NS / "loot_table" / "blocks"
    lt_dir.mkdir(parents=True, exist_ok=True)
    for b in BLOCKS:
        bid = b["id"]
        path = lt_dir / f"{bid}.json"
        if not path.exists():
            cc.write_json(
                path,
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "rolls": 1,
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [
                                {"type": "minecraft:item", "name": f"{MOD_NS}:{bid}"}
                            ],
                        }
                    ],
                },
            )
            added += 1
    return added


def main() -> None:
    assert ASSET_POLICY == "PERMISSIVE_EXTRACT"
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    data_counts = extract_mod_data()
    asset_count = cc.extract_assets(JAR_PATH, MOD_DIR, [MOD_NS])
    asset_fixes = normalize_extracted_assets()
    loot_added = ensure_block_loot_tables()
    data_counts["loot_tables"] += loot_added
    write_horizon_declarations()
    write_lang_supplement()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # Bundle NOTICE inside mod/ so it ships inside the packaged .hmod archive
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")

    # Emit icon if present in jar root
    with zipfile.ZipFile(JAR_PATH) as z:
        if "icon.png" in z.namelist():
            (MOD_DIR / "icon.png").write_bytes(z.read("icon.png"))

    print(
        f"[PERMISSIVE_EXTRACT] blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"assets={asset_count} asset_fixes={asset_fixes} "
        f"data={data_counts} loot_added={loot_added} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
