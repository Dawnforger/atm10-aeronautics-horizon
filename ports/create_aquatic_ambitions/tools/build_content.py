#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Create Aquatic Ambitions from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT License, Davi Oliva).
Converts:
  - Assets (blockstates, models, textures, lang; skipping 3 unreferenced orphan item models)
  - Horizon 26.4.1 item model definitions (assets/create_aquatic_ambitions/items/*.json)
  - Horizon 26.4.1 content declarations (blocks, items, creative tab)
  - Loot tables (26.4.1 format: single `condition` with `type`)
  - Recipes (26.4.1 format: flat ingredient strings, stripping neoforge:conditions,
    skipping optional-mod recipes that require absent mods like upgrade_aquatic / create)
  - Tags (block/item/fluid tags filtered to resolvable entries)
  - Conduit effect definitions (24 JSON files kept for data parity)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/create_aquatic_ambitions-1.21.1-2.0.4.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "create_aquatic_ambitions"

# Registered blocks & items from CAABlocks.java / CAAItems.java
STANDALONE_ITEMS = [
    "prismarine_alloy",
    "prismarine_alloy_rod",
    "calcium_rich_powder",
    "spiky_shell",
    "suspicious_rock",
]
BLOCK_ITEMS = [
    "prismarine_alloy_block",
    "mechanical_conduit",
]
ALL_ITEMS = [f"{NS}:{i}" for i in BLOCK_ITEMS + STANDALONE_ITEMS]

# Orphan item models present in jar but not registered in CAAItems and missing textures
ORPHAN_ITEM_MODELS = {
    f"assets/{NS}/models/item/flint_shard.json",
    f"assets/{NS}/models/item/polished_quartz_tine.json",
    f"assets/{NS}/models/item/prismarine_rod.json",
}

# Namespaces available in standalone Horizon + this mod (no Create / Upgrade Aquatic yet)
AVAILABLE_MODS = {"minecraft", NS, "c"}


def loot_26(node):
    """Convert a 1.21.1 loot table node into Horizon 26.4.1 format."""
    if isinstance(node, list):
        return [loot_26(n) for n in node]
    if not isinstance(node, dict):
        return node
    out = {}
    for k, v in node.items():
        if k == "conditions":
            conds = []
            for c in v:
                if isinstance(c, dict):
                    cc_cond = dict(c)
                    ctype = cc_cond.pop("condition", None)
                    if ctype == "minecraft:block_state_property":
                        ctype = "minecraft:match_block"
                    if ctype is not None:
                        cc_cond["type"] = ctype
                    conds.append(loot_26(cc_cond))
            if len(conds) == 1:
                out["condition"] = conds[0]
            elif len(conds) > 1:
                out["condition"] = {"type": "minecraft:all_of", "terms": conds}
        elif k == "functions":
            out["modifier"] = [
                loot_26({("type" if fk == "function" else fk): fv for fk, fv in fn.items()})
                for fn in v
            ]
        elif k == "rolls" and isinstance(v, float) and v.is_integer():
            out[k] = int(v)
        elif k == "bonus_rolls" and not v:
            continue
        elif k == "neoforge:conditions":
            continue
        else:
            out[k] = loot_26(v)
    return out


def qualify_vanilla_entity_textures(model_obj: dict) -> dict:
    """Prefix unqualified vanilla entity/conduit/* refs with `minecraft:` so MC 26.4.1 & auditors resolve them."""
    tex = model_obj.get("textures")
    if not isinstance(tex, dict):
        return model_obj
    out = dict(model_obj)
    new_tex = {}
    for k, v in tex.items():
        if isinstance(v, str) and ":" not in v and not v.startswith("#") and v.startswith("entity/"):
            new_tex[k] = f"minecraft:{v}"
        else:
            new_tex[k] = v
    out["textures"] = new_tex
    return out


def shift_element_y(elem: dict, dy: float) -> dict:
    e = dict(elem)
    e["from"] = [e["from"][0], e["from"][1] + dy, e["from"][2]]
    e["to"] = [e["to"][0], e["to"][1] + dy, e["to"][2]]
    if "rotation" in e and isinstance(e["rotation"], dict) and "origin" in e["rotation"]:
        rot = dict(e["rotation"])
        orig = rot["origin"]
        rot["origin"] = [orig[0], orig[1] + dy, orig[2]]
        e["rotation"] = rot
    return e


def convert_ingredient_26(ing):
    """Convert a 1.21.1 recipe ingredient object to 26.4.1 flat string."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing:
            return ing["item"]
        if "tag" in ing:
            return f"#{ing['tag']}"
    if isinstance(ing, list):
        return [convert_ingredient_26(x) for x in ing]
    return ing


def ingredient_refs(val):
    """Extract all namespace:id references from a converted ingredient value."""
    refs = []
    if isinstance(val, str):
        refs.append(val.lstrip("#"))
    elif isinstance(val, list):
        for x in val:
            refs.extend(ingredient_refs(x))
    elif isinstance(val, dict):
        for k in ("id", "item", "tag", "fluid"):
            if k in val and isinstance(val[k], str):
                refs.append(val[k])
    return refs


def refs_available(refs: list[str]) -> bool:
    for r in refs:
        if ":" in r:
            ns = r.split(":", 1)[0]
            if ns not in AVAILABLE_MODS:
                return False
    return True


def clean_generated_dirs():
    for d in (MOD_DIR / "assets", MOD_DIR / "data"):
        if d.exists():
            shutil.rmtree(d)
        d.mkdir(parents=True, exist_ok=True)


def write_horizon_declarations():
    # Blocks (exact templates/properties from CAABlocks.java, CAAShapes.java, MechanicalConduitBlock.java)
    block_dir = MOD_DIR / "data" / NS / "horizon" / "block"
    cc.write_json(
        block_dir / "prismarine_alloy_block.json",
        {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "requires_tool": True,
            },
        },
    )
    cc.write_json(
        block_dir / "mechanical_conduit.json",
        {
            "template": "minecraft:copper_block",
            "item": True,
            "state_properties": {
                "conduit": {
                    "type": "enum",
                    "values": ["idle", "awakened"],
                },
                "waterlogged": {
                    "type": "boolean",
                },
            },
            "default_state": {
                "conduit": "idle",
                "waterlogged": "false",
            },
            "state_light": {
                "properties": ["conduit"],
                "values": {
                    "idle": 8,
                    "awakened": 15,
                },
            },
            # CAAShapes.MECH_CONDUIT_SHAPE is (1, -2, 1, 15, 14, 15) in 1/16ths.
            # Horizon clamps minY cleanly to 0 while keeping the exact X/Z/top footprint.
            "shapes": {
                "default": [[1 / 16, 0.0, 1 / 16, 15 / 16, 14 / 16, 15 / 16]],
            },
        },
    )
    cc.write_json(
        block_dir / "fake_active_conduit.json",
        {
            "template": "minecraft:conduit",
            "item": False,
        },
    )

    # Standalone items
    item_dir = MOD_DIR / "data" / NS / "horizon" / "item"
    for item_id in STANDALONE_ITEMS:
        cc.write_json(
            item_dir / f"{item_id}.json",
            {
                "template": "minecraft:prismarine_shard"
                if "prismarine" in item_id
                else "minecraft:nautilus_shell"
                if "shell" in item_id
                else "minecraft:glowstone_dust"
                if "powder" in item_id
                else "minecraft:flint",
            },
        )

    # Creative tab
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "main.json",
        {
            "title": f"itemGroup.{NS}",
            "icon": f"{NS}:mechanical_conduit",
            "items": ALL_ITEMS,
        },
    )


def extract_assets_and_item_defs(z: zipfile.ZipFile) -> dict[str, int]:
    copied = 0
    skipped = 0
    for name in sorted(z.namelist()):
        if not name.startswith(f"assets/{NS}/") or name.endswith("/"):
            continue
        if name in ORPHAN_ITEM_MODELS:
            skipped += 1
            continue
        # Ponder NBT scenes are Create-only client assets; keep them omitted from .hmod
        if "/ponder/" in name:
            skipped += 1
            continue
        dest = MOD_DIR / name
        raw = z.read(name)
        if name.startswith(f"assets/{NS}/models/block/") and name.endswith(".json"):
            model_obj = qualify_vanilla_entity_textures(json.loads(raw.decode("utf-8")))
            cc.write_json(dest, model_obj)
        else:
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(raw)
        copied += 1

    # Build in-world core models for idle vs awakened mechanical_conduit multipart blockstate
    item_model = json.loads(z.read(f"assets/{NS}/models/block/mechanical_conduit/item.json").decode("utf-8"))
    head_elem = next(e for e in item_model["elements"] if e.get("name") == "head")
    idle_head = dict(head_elem)
    idle_head["faces"] = {
        fn: {**fv, "texture": "#0"} for fn, fv in head_elem["faces"].items()
    }
    cc.write_json(
        MOD_DIR / f"assets/{NS}/models/block/conduit_core_idle.json",
        {
            "render_type": "minecraft:cutout",
            "texture_size": [32, 16],
            "textures": {
                "0": "minecraft:entity/conduit/base",
                "particle": "minecraft:entity/conduit/base",
            },
            "elements": [idle_head],
        },
    )

    cage_model = json.loads(z.read(f"assets/{NS}/models/block/conduit_cage.json").decode("utf-8"))
    eye_model = json.loads(z.read(f"assets/{NS}/models/block/conduit_eye.json").decode("utf-8"))
    awakened_elements = [shift_element_y(e, 2) for e in cage_model["elements"]]
    eye_ns = shift_element_y(eye_model["elements"][0], 2)
    awakened_elements.append(eye_ns)
    awakened_elements.append(
        {
            "name": "eye_ew",
            "from": [8, 7.5, 5.5],
            "to": [8, 12.5, 10.5],
            "faces": {
                "east": {"uv": [0, 0, 8, 8], "texture": "#1"},
                "west": {"uv": [0, 0, 8, 8], "texture": "#1"},
            },
        }
    )
    cc.write_json(
        MOD_DIR / f"assets/{NS}/models/block/conduit_core_awakened.json",
        {
            "render_type": "minecraft:cutout",
            "texture_size": [64, 64],
            "textures": {
                "0": "minecraft:entity/conduit/cage",
                "1": "minecraft:entity/conduit/open_eye",
                "particle": "minecraft:entity/conduit/cage",
            },
            "elements": awakened_elements,
        },
    )

    cc.write_json(
        MOD_DIR / f"assets/{NS}/blockstates/mechanical_conduit.json",
        {
            "multipart": [
                {"apply": {"model": f"{NS}:block/mechanical_conduit/block"}},
                {
                    "when": {"conduit": "idle"},
                    "apply": {"model": f"{NS}:block/conduit_core_idle"},
                },
                {
                    "when": {"conduit": "awakened"},
                    "apply": {"model": f"{NS}:block/conduit_core_awakened"},
                },
            ]
        },
    )

    # Generate Horizon 26.4.1 item model definitions (assets/<ns>/items/<id>.json)
    for item_id in STANDALONE_ITEMS:
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")
    cc.write_item_definition(MOD_DIR, NS, "prismarine_alloy_block", f"{NS}:block/prismarine_alloy_block")
    cc.write_item_definition(MOD_DIR, NS, "mechanical_conduit", f"{NS}:block/mechanical_conduit/item")

    return {"assets_copied": copied, "assets_skipped": skipped, "generated_models": 2, "item_defs": len(ALL_ITEMS)}


def extract_and_convert_data(z: zipfile.ZipFile) -> dict[str, int]:
    counts = {
        "recipes_copied": 0,
        "recipes_skipped_deps": 0,
        "loot_tables": 0,
        "conduit_effects": 0,
        "tags": 0,
        "advancements_skipped": 0,
    }

    for name in sorted(z.namelist()):
        if not name.startswith("data/") or name.endswith("/"):
            continue
        parts = name.split("/")
        if len(parts) < 4:
            continue
        ns, folder = parts[1], parts[2]

        # Skip neoforge global loot modifiers (handled natively via block_drops hook for 20 vanilla corals)
        if folder == "loot_modifiers":
            continue

        # Skip recipe advancements (references skipped create recipes & uses 1.21 format)
        if folder == "advancement":
            counts["advancements_skipped"] += 1
            continue

        # Only extract our namespace, plus c/minecraft tags (avoid claiming create namespace!)
        if ns not in (NS, "c", "minecraft"):
            continue
        if ns in ("c", "minecraft") and folder != "tags":
            continue

        raw = z.read(name)
        if not name.endswith(".json"):
            continue
        obj = json.loads(raw.decode("utf-8"))

        if folder == "loot_table" and ns == NS:
            if name.endswith("/fake_active_conduit.json"):
                converted = {
                    "type": "minecraft:block",
                    "pools": [],
                    "random_sequence": f"{NS}:blocks/fake_active_conduit",
                }
            else:
                converted = loot_26(obj)
            cc.write_json(MOD_DIR / name, converted)
            counts["loot_tables"] += 1
            continue

        if folder == "recipe" and ns == NS:
            if not cc.should_keep_neoforge_conditions(obj, AVAILABLE_MODS):
                counts["recipes_skipped_deps"] += 1
                continue
            obj = cc.strip_neoforge_conditions(obj)
            rtype = obj.get("type", "")

            # Skip Create-only processing recipe types
            if rtype.startswith("create:"):
                counts["recipes_skipped_deps"] += 1
                continue

            # Convert ingredients/results to check namespace availability & 26.4.1 shape
            refs = []
            if rtype == "minecraft:crafting_shaped":
                obj["key"] = {k: convert_ingredient_26(v) for k, v in obj.get("key", {}).items()}
                for v in obj["key"].values():
                    refs.extend(ingredient_refs(v))
                refs.extend(ingredient_refs(obj.get("result")))
            elif rtype == "minecraft:crafting_shapeless":
                obj["ingredients"] = [convert_ingredient_26(v) for v in obj.get("ingredients", [])]
                for v in obj["ingredients"]:
                    refs.extend(ingredient_refs(v))
                refs.extend(ingredient_refs(obj.get("result")))
            elif rtype == "minecraft:smelting":
                obj["ingredient"] = convert_ingredient_26(obj.get("ingredient"))
                refs.extend(ingredient_refs(obj["ingredient"]))
                refs.extend(ingredient_refs(obj.get("result")))
            elif rtype == f"{NS}:channeling":
                for ing in obj.get("ingredients", []):
                    refs.extend(ingredient_refs(ing))
                for res in obj.get("results", []):
                    refs.extend(ingredient_refs(res))

            if not refs_available(refs):
                counts["recipes_skipped_deps"] += 1
                continue

            cc.write_json(MOD_DIR / name, obj)
            counts["recipes_copied"] += 1
            continue

        if folder == "tags":
            # Filter tag values to keep only vanilla/CAA/c entries (preserving optional entries cleanly).
            # Deduplicate and mark NeoForge-only vanilla-namespace fluids like minecraft:milk optional.
            vals = obj.get("values", [])
            new_vals = []
            seen_ids = set()
            for v in vals:
                vid = v.get("id", "") if isinstance(v, dict) else v
                if isinstance(vid, str) and ":" in vid:
                    vns = vid.split(":", 1)[0].lstrip("#")
                    if vns not in AVAILABLE_MODS:
                        continue
                if isinstance(vid, str):
                    if vid in seen_ids:
                        continue
                    seen_ids.add(vid)
                if vid == "minecraft:milk":
                    new_vals.append({"id": "minecraft:milk", "required": False})
                else:
                    new_vals.append(v)
            obj_out = dict(obj)
            obj_out["values"] = new_vals
            # Skip minecraft:leaves coral override tags only if empty; keep valid tags
            if ns == "minecraft" and name.endswith("/leaves.json"):
                # Don't override leaves tag with corals in standalone Horizon unless wanted;
                # our block_drops hook gives exact silkless coral drops.
                continue
            cc.write_json(MOD_DIR / name, obj_out)
            counts["tags"] += 1
            continue

        if ns == NS and folder == NS:
            # conduit_effect/*.json definitions (24 files)
            cc.write_json(MOD_DIR / name, obj)
            counts["conduit_effects"] += 1
            continue

    return counts


def main():
    clean_generated_dirs()
    write_horizon_declarations()
    with zipfile.ZipFile(JAR_PATH) as z:
        asset_counts = extract_assets_and_item_defs(z)
        data_counts = extract_and_convert_data(z)
    lic = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Also copy NOTICE into mod/ so attribution ships inside the packed .hmod
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.is_file():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
    print(f"[PERMISSIVE_EXTRACT] assets={asset_counts} data={data_counts} licenses={lic}")


if __name__ == "__main__":
    main()
