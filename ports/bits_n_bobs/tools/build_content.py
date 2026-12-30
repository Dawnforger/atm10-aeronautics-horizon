#!/usr/bin/env python3
"""Generate Horizon 26.4.1 mod/assets and mod/data for Create Bits 'n' Bobs.

Asset policy: PERMISSIVE_EXTRACT (MIT license declared in META-INF/neoforge.mods.toml).
Extracts assets/data from bits_n_bobs-2.3.5.jar, normalizes loot tables & recipes to
Horizon 26.4.1 format, registers all 148 blocks + 1 item-only entry + creative tab,
and writes clean vanilla-loader fallback JSON for the 3 NeoForge OBJ models.
"""
from __future__ import annotations

import json
import re
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/bits_n_bobs-2.3.5.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

MOD_ID = "bits_n_bobs"
ASSET_NAMESPACES = {"bits_n_bobs"}
TAG_NAMESPACES = {"bits_n_bobs", "c", "minecraft"}

ITEM_ONLY = ["test_rope"]

# Valid Horizon 26.4.1 recipe types that need no external mod serializer
VANILLA_RECIPE_TYPES = {
    "minecraft:crafting_shaped",
    "minecraft:crafting_shapeless",
    "minecraft:stonecutting",
}


# Clean-room vanilla/local fallbacks for Create base parents & textures when running standalone
# (no Create jar assets are copied into bits_n_bobs.hmod).
CREATE_PARENT_FALLBACKS = {
    "create:block/encased_shaft/block": "minecraft:block/block",
    "create:block/encased_shaft/item": "minecraft:block/block",
    "create:block/large_wheels": "minecraft:block/block",
    "create:block/metal_girder/block_x": "minecraft:block/block",
}

CREATE_TEXTURE_FALLBACKS = {
    "create:block/andesite_casing": "minecraft:block/andesite",
    "create:block/andesite_encased_cogwheel_side": "minecraft:block/polished_andesite",
    "create:block/andesite_encased_cogwheel_side_connected": "minecraft:block/polished_andesite",
    "create:block/axis": "minecraft:block/stripped_spruce_log",
    "create:block/axis_top": "minecraft:block/stripped_spruce_log_top",
    "create:block/bearing_top": "minecraft:block/spruce_planks",
    "create:block/brass_casing": "minecraft:block/gold_block",
    "create:block/brass_encased_cogwheel_side": "minecraft:block/raw_gold_block",
    "create:block/brass_encased_cogwheel_side_connected": "minecraft:block/raw_gold_block",
    "create:block/brass_gearbox": "minecraft:block/gold_block",
    "create:block/chute_large": "minecraft:block/iron_block",
    "create:block/cogwheel": "minecraft:block/spruce_planks",
    "create:block/cogwheel_axis": "minecraft:block/stripped_spruce_log",
    "create:block/contact_back": "minecraft:block/iron_block",
    "create:block/contact_front": "minecraft:block/copper_block",
    "create:block/contact_side": "minecraft:block/iron_block",
    "create:block/contact_side_powered": "minecraft:block/redstone_block",
    "create:block/gearbox": "minecraft:block/andesite",
    "create:block/girder": "minecraft:block/iron_block",
    "create:block/industrial_iron_block": "minecraft:block/iron_block",
    "create:block/large_cogwheel": "minecraft:block/spruce_planks",
    "create:block/pipes": "minecraft:block/copper_block",
    "create:block/pole_end": "minecraft:block/iron_block",
    "create:block/seat/bottom": "minecraft:block/spruce_planks",
    "create:block/weathered_iron_block": "minecraft:block/deepslate",
}


VANILLA_TEXTURE_RENAMES_26 = {
    "minecraft:block/chain": "minecraft:block/iron_chain",
}


def qualify_vanilla_ref(ref: str) -> str:
    """Qualify unqualified `block/...` or `item/...` refs with `minecraft:` and apply 26.4.1 renames."""
    out = ref
    if ":" not in out and (out.startswith("block/") or out.startswith("item/")):
        out = f"minecraft:{out}"
    return VANILLA_TEXTURE_RENAMES_26.get(out, out)


def remap_create_model_refs(obj: dict) -> tuple[dict, bool]:
    """Replace missing `create:` parent/texture references and qualify vanilla refs."""
    changed = False
    out = dict(obj)
    par = out.get("parent")
    if isinstance(par, str):
        new_par = CREATE_PARENT_FALLBACKS.get(par, par)
        if ":" not in new_par and (new_par.startswith("block/") or new_par.startswith("item/")):
            new_par = f"minecraft:{new_par}"
        if new_par != par:
            out["parent"] = new_par
            changed = True
    tex = out.get("textures")
    if isinstance(tex, dict):
        new_tex = {}
        for k, v in tex.items():
            if isinstance(v, str) and not v.startswith("#"):
                nv = CREATE_TEXTURE_FALLBACKS.get(v, v)
                nv = qualify_vanilla_ref(nv)
                if nv != v:
                    changed = True
                new_tex[k] = nv
            else:
                new_tex[k] = v
        out["textures"] = new_tex
    return out, changed


def collect_blockstate_props(bs_obj: dict) -> dict[str, list[str]]:
    """Collect sorted property -> possible values map from a blockstate JSON."""
    pv: dict[str, set[str]] = {}
    if "variants" in bs_obj and isinstance(bs_obj["variants"], dict):
        for k in bs_obj["variants"]:
            if not k:
                continue
            for kv in k.split(","):
                if "=" in kv:
                    p, v = kv.split("=", 1)
                    pv.setdefault(p, set()).add(v)
    if "multipart" in bs_obj and isinstance(bs_obj["multipart"], list):
        def walk(d: object) -> None:
            if isinstance(d, dict):
                for k, v in d.items():
                    if k in ("OR", "AND") and isinstance(v, list):
                        for item in v:
                            walk(item)
                    elif isinstance(v, str):
                        for part in v.split("|"):
                            pv.setdefault(k, set()).add(part)
        for mp in bs_obj["multipart"]:
            if isinstance(mp, dict) and "when" in mp:
                walk(mp["when"])
    return {k: sorted(vs) for k, vs in sorted(pv.items())}


def props_to_horizon_state_defs(name: str, props: dict[str, list[str]]) -> tuple[dict, dict]:
    """Convert extracted blockstate props to Horizon `state_properties` & `default_state`."""
    state_props: dict[str, dict] = {}
    defaults: dict[str, str] = {}
    for prop, values in props.items():
        if not values:
            continue
        # Ensure wall blocks / chairs with partial multipart keys still have valid complete sets
        if set(values) <= {"false", "true"}:
            state_props[prop] = {"type": "boolean"}
            if prop in ("up", "left_arm", "right_arm"):
                defaults[prop] = "true"
            else:
                defaults[prop] = "false"
        elif prop == "face":
            state_props[prop] = {"type": "enum", "values": values}
            defaults[prop] = "wall" if "wall" in values else values[0]
        elif prop == "power":
            all_powers = [str(i) for i in range(16)]
            state_props[prop] = {"type": "enum", "values": all_powers}
            defaults[prop] = "0"
        elif prop == "facing":
            all_vals = values if len(values) in (4, 6) else ["north", "south", "west", "east", "up", "down"]
            state_props[prop] = {"type": "enum", "values": all_vals}
            defaults[prop] = "north" if "north" in all_vals else all_vals[0]
        elif prop == "orientation":
            all_vals = ["down", "up", "north", "south", "west", "east"]
            state_props[prop] = {"type": "enum", "values": all_vals}
            defaults[prop] = "north"
        elif prop == "axis":
            state_props[prop] = {"type": "enum", "values": values}
            defaults[prop] = "y" if "y" in values else values[0]
        else:
            # Make sure wall sides always include none/low/tall
            if name.endswith("_tile_wall") and prop in ("east", "north", "south", "west"):
                vals = ["none", "low", "tall"]
                state_props[prop] = {"type": "enum", "values": vals}
                defaults[prop] = "none"
            else:
                state_props[prop] = {"type": "enum", "values": values}
                defaults[prop] = values[0]
    return state_props, defaults


def make_horizon_block_def(name: str, bs_obj: dict) -> dict:
    """Build a Horizon 26.4.1 `data/bits_n_bobs/horizon/block/<name>.json` record."""
    if name.endswith("_tiles"):
        return {
            "template": "minecraft:stone",
            "item": True,
            "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "requires_tool": True},
        }
    if name.endswith("_tile_slab"):
        return {
            "template": "minecraft:stone_slab",
            "item": True,
            "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "requires_tool": True},
        }
    if name.endswith("_tile_stairs"):
        return {
            "template": "minecraft:stone_stairs",
            "item": True,
            "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "requires_tool": True},
        }
    if name.endswith("_tile_wall"):
        return {
            "template": "minecraft:cobblestone_wall",
            "item": True,
            "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "requires_tool": True},
        }

    # Non-tile blocks: choose best matching vanilla template and attach exact state_properties
    props = collect_blockstate_props(bs_obj)
    state_props, defaults = props_to_horizon_state_defs(name, props)

    if name.endswith("_chair"):
        template = "minecraft:oak_planks"
        bprops = {"hardness": 1.5, "explosion_resistance": 3.0, "sounds": "minecraft:oak_planks", "occludes": False}
    elif name in ("brass_lamp", "lightbulb", "headlamp"):
        template = "minecraft:glass"
        bprops = {"hardness": 0.5, "explosion_resistance": 1.0, "sounds": "minecraft:glass", "occludes": False}
    elif name in ("chain_rope", "chain_pulley_magnet"):
        template = "minecraft:iron_block"
        bprops = {"hardness": 1.5, "explosion_resistance": 3.0, "sounds": "minecraft:iron_chain", "occludes": False}
    elif "grating" in name or "truss" in name or "strut" in name or "girder" in name or "bracket" in name:
        template = "minecraft:iron_block"
        bprops = {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False}
    elif "nixie" in name:
        template = "minecraft:iron_block"
        bprops = {"hardness": 1.5, "explosion_resistance": 3.0, "sounds": "minecraft:glass", "occludes": False}
    elif "cogwheel" in name or "piston_extension_pole" in name or "encased_shaft" in name:
        template = "minecraft:spruce_planks"
        bprops = {"hardness": 1.5, "explosion_resistance": 3.0, "sounds": "minecraft:oak_planks", "occludes": False}
    else:
        template = "minecraft:iron_block"
        bprops = {"hardness": 2.5, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False}

    record: dict = {
        "template": template,
        "item": True,
        "properties": bprops,
    }
    if state_props:
        record["state_properties"] = state_props
        record["default_state"] = defaults
    return record


def convert_ingredient_26(ing: object) -> object:
    """Convert 1.21.1 recipe ingredient object to Horizon 26.4.1 string/list form."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing:
            return ing["item"]
        if "tag" in ing:
            return f"#{ing['tag']}"
        return ing
    if isinstance(ing, list):
        return [convert_ingredient_26(x) for x in ing]
    return ing


def convert_recipe_26(obj: dict) -> dict | None:
    """Convert a 1.21.1 vanilla recipe to Horizon 26.4.1 format.

    Returns None if the recipe uses an unsupported serializer or references an
    external mod item/tag (`create:*`, `c:*`) that does not exist standalone.
    """
    rtype = obj.get("type", "")
    if rtype not in VANILLA_RECIPE_TYPES:
        return None
    raw_str = json.dumps(obj)
    # Skip recipes depending on unregistered external mods/tags in standalone Horizon
    for pat in ('"create:', '"#create:', '"#c:', '"c:'):
        if pat in raw_str:
            return None

    out = cc.strip_neoforge_conditions(obj)
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: convert_ingredient_26(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [convert_ingredient_26(v) for v in out["ingredients"]]
    elif rtype == "minecraft:stonecutting" and "ingredient" in out:
        out["ingredient"] = convert_ingredient_26(out["ingredient"])
    return out


def convert_loot_condition_26(c: dict) -> dict:
    """Convert a 1.21.1 loot condition to Horizon 26.4.1 `{"type": ...}` shape."""
    ctype = c.get("condition", c.get("type", ""))
    if ctype in ("minecraft:block_state_property", "block_state_property"):
        res: dict = {"type": "minecraft:match_block", "blocks": c.get("block", "")}
        if "properties" in c:
            res["state"] = c["properties"]
        return res
    if ctype == "minecraft:survives_explosion":
        return {"type": "minecraft:survives_explosion"}
    out = {k: v for k, v in c.items() if k not in ("condition", "neoforge:conditions")}
    out["type"] = ctype
    return out


def normalize_int_number(val: object) -> object:
    """Convert integer-valued floats (e.g. `1.0`) to JSON ints for Horizon 26.4.1 schema."""
    if isinstance(val, float) and val.is_integer():
        return int(val)
    return val


def convert_loot_function_26(f: dict) -> dict:
    """Convert a 1.21.1 loot function to Horizon 26.4.1 `modifier` shape."""
    ftype = f.get("function", f.get("type", ""))
    out = {k: v for k, v in f.items() if k not in ("function", "conditions", "neoforge:conditions")}
    if "count" in out:
        out["count"] = normalize_int_number(out["count"])
    out["type"] = ftype
    if "conditions" in f and isinstance(f["conditions"], list):
        conds = [convert_loot_condition_26(c) for c in f["conditions"] if isinstance(c, dict)]
        if len(conds) == 1:
            out["condition"] = conds[0]
        elif conds:
            out["condition"] = conds
    return out


def convert_loot_table_26(table: dict, block_name: str | None = None) -> dict:
    """Convert a 1.21.1 block loot table into Horizon 26.4.1 format (matching occultism-port)."""
    out: dict = {}
    for k in ("type", "random_sequence"):
        if k in table:
            out[k] = table[k]
    pools = []
    for pool in table.get("pools", []):
        if not isinstance(pool, dict):
            continue
        p: dict = {}
        if "rolls" in pool:
            p["rolls"] = normalize_int_number(pool["rolls"])
        if "bonus_rolls" in pool and pool["bonus_rolls"] != 0.0:
            p["bonus_rolls"] = normalize_int_number(pool["bonus_rolls"])
        if "conditions" in pool and isinstance(pool["conditions"], list):
            conds = [convert_loot_condition_26(c) for c in pool["conditions"] if isinstance(c, dict)]
            if len(conds) == 1:
                p["condition"] = conds[0]
            elif conds:
                p["condition"] = conds
        entries = []
        raw_entries = pool.get("entries", [])
        for entry in raw_entries:
            if not isinstance(entry, dict):
                continue
            e: dict = {}
            for ek in ("type", "name", "weight", "quality"):
                if ek in entry:
                    e[ek] = entry[ek]
            # Standalone fallback for drops referencing unregistered `create:*` items.
            if e.get("type") == "minecraft:item" and isinstance(e.get("name"), str) and e["name"].startswith("create:"):
                # Multi-pool table (e.g. weathered_metal_girder_encased_shaft) already drops a
                # valid bits_n_bobs block in another pool, so skip the extra create:* pool.
                if len(table.get("pools", [])) > 1:
                    continue
                if block_name:
                    e["name"] = f"{MOD_ID}:{block_name}"
                else:
                    continue
            if "conditions" in entry and isinstance(entry["conditions"], list):
                conds = [convert_loot_condition_26(c) for c in entry["conditions"] if isinstance(c, dict)]
                if len(conds) == 1:
                    e["condition"] = conds[0]
                elif conds:
                    e["condition"] = conds
            if "functions" in entry and isinstance(entry["functions"], list):
                mods = [convert_loot_function_26(f) for f in entry["functions"] if isinstance(f, dict)]
                if len(mods) == 1:
                    e["modifier"] = mods[0]
                elif mods:
                    e["modifier"] = mods
            entries.append(e)
        if not entries:
            continue
        p["entries"] = entries
        pools.append(p)
    out["pools"] = pools
    return out


def soften_foreign_tag_refs(tag: dict) -> dict:
    """Mark every non-vanilla, non-bits_n_bobs tag entry as `required: false`.

    Unresolved required entries (`create:*`, `#c:*`, ...) make Horizon abort the whole
    resource-pack load, so foreign references must be optional in standalone builds.
    """
    def soften(entry: object) -> object:
        if isinstance(entry, str):
            ref = entry.lstrip("#")
            ns = ref.split(":", 1)[0] if ":" in ref else "minecraft"
            if ns in ("minecraft", MOD_ID):
                return entry
            return {"id": entry, "required": False}
        if isinstance(entry, dict):
            ref = str(entry.get("id", "")).lstrip("#")
            ns = ref.split(":", 1)[0] if ":" in ref else "minecraft"
            if ns not in ("minecraft", MOD_ID):
                return {**entry, "required": False}
        return entry

    out = dict(tag)
    for key in ("values", "remove"):
        if isinstance(out.get(key), list):
            out[key] = [soften(e) for e in out[key]]
    return out


def pick_item_model_id(znames: set[str], block_id: str) -> str:
    """Pick the best existing model path for a block's Horizon 26.4.1 item definition."""
    if f"assets/{MOD_ID}/models/item/{block_id}.json" in znames:
        return f"{MOD_ID}:item/{block_id}"
    if f"assets/{MOD_ID}/models/block/{block_id}.json" in znames:
        return f"{MOD_ID}:block/{block_id}"
    return f"{MOD_ID}:block/{block_id}"


def first_blockstate_model(bs_obj: dict) -> str | None:
    """Fallback: grab the first model referenced by a blockstate JSON."""
    def extract(val: object) -> str | None:
        if isinstance(val, dict) and isinstance(val.get("model"), str):
            return val["model"]
        if isinstance(val, list) and val:
            return extract(val[0])
        return None
    if "variants" in bs_obj and isinstance(bs_obj["variants"], dict):
        for v in bs_obj["variants"].values():
            m = extract(v)
            if m:
                return m
    if "multipart" in bs_obj and isinstance(bs_obj["multipart"], list):
        for mp in bs_obj["multipart"]:
            if isinstance(mp, dict):
                m = extract(mp.get("apply"))
                if m:
                    return m
    return None


def main() -> None:
    # Clean generated directories so stale files never linger
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)

    counts = {
        "assets_copied": 0,
        "obj_models_replaced": 0,
        "blocks_registered": 0,
        "items_registered": 0,
        "item_defs_written": 0,
        "loot_tables": 0,
        "recipes_kept": 0,
        "recipes_skipped_external": 0,
        "recipes_skipped_serializer": 0,
        "tags_copied": 0,
        "advancements_skipped": 0,
        "worldgen_skipped": 0,
    }

    with zipfile.ZipFile(JAR_PATH) as z:
        znames = set(z.namelist())

        # 1. Extract permissive assets (skip minecraft/ texture overrides)
        for name in sorted(znames):
            if not name.startswith("assets/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 3 or parts[1] not in ASSET_NAMESPACES:
                continue
            dest = MOD_DIR / name
            raw = z.read(name)
            # Replace neoforge:obj models & remap missing create: parent/texture refs
            if "/models/" in name and name.endswith(".json"):
                try:
                    mobj = json.loads(raw.decode("utf-8"))
                except Exception:
                    mobj = None
                if isinstance(mobj, dict):
                    if mobj.get("loader") == "neoforge:obj":
                        fallback = {
                            "parent": "minecraft:block/cube_all",
                            "textures": {
                                "all": "bits_n_bobs:block/gigantic_cog"
                                if "gigantic" in name
                                else "minecraft:block/spruce_planks"
                            },
                        }
                        cc.write_json(dest, fallback)
                        counts["obj_models_replaced"] += 1
                        counts["assets_copied"] += 1
                        continue
                    remapped, changed = remap_create_model_refs(mobj)
                    if changed:
                        cc.write_json(dest, remapped)
                        counts["assets_copied"] += 1
                        continue
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(raw)
            counts["assets_copied"] += 1

        # 2. Register all 148 blocks from assets/bits_n_bobs/blockstates/*.json
        bs_names = sorted(
            n.split("/")[-1][:-5]
            for n in znames
            if n.startswith(f"assets/{MOD_ID}/blockstates/") and n.endswith(".json")
        )
        creative_items: list[str] = []
        for bname in bs_names:
            bs_obj = json.loads(z.read(f"assets/{MOD_ID}/blockstates/{bname}.json").decode("utf-8"))
            hblock = make_horizon_block_def(bname, bs_obj)
            cc.write_json(MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{bname}.json", hblock)
            counts["blocks_registered"] += 1
            creative_items.append(f"{MOD_ID}:{bname}")

            # Ensure Horizon 26.4.1 item model definition exists
            if f"assets/{MOD_ID}/models/item/{bname}.json" in znames:
                mid = f"{MOD_ID}:item/{bname}"
            elif f"assets/{MOD_ID}/models/block/{bname}.json" in znames:
                mid = f"{MOD_ID}:block/{bname}"
            else:
                mid = first_blockstate_model(bs_obj) or f"{MOD_ID}:block/{bname}"
            cc.write_item_definition(MOD_DIR, MOD_ID, bname, mid)
            counts["item_defs_written"] += 1

        # 3. Register item-only entries
        for iname in ITEM_ONLY:
            cc.write_json(
                MOD_DIR / "data" / MOD_ID / "horizon" / "item" / f"{iname}.json",
                {"template": "minecraft:lead"},
            )
            cc.write_item_definition(MOD_DIR, MOD_ID, iname, f"{MOD_ID}:item/{iname}")
            counts["items_registered"] += 1
            counts["item_defs_written"] += 1
            creative_items.append(f"{MOD_ID}:{iname}")

        # 4. Creative tab listing all mod blocks & items
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / f"{MOD_ID}.json",
            {
                "title": "itemGroup.bits_n_bobs.base",
                "icon": f"{MOD_ID}:brass_lamp",
                "items": creative_items,
            },
        )

        # 5. Convert loot tables, recipes, tags; skip unsupported advancements & world_preset
        for name in sorted(znames):
            if not name.startswith("data/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if folder == "advancement":
                counts["advancements_skipped"] += 1
                continue
            if folder == "worldgen" or name.startswith("data/minecraft/tags/worldgen/"):
                counts["worldgen_skipped"] += 1
                continue

            if folder == "loot_table" and ns == MOD_ID and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                bname = Path(name).stem if "/blocks/" in name else None
                converted = convert_loot_table_26(obj, block_name=bname)
                cc.write_json(MOD_DIR / name, converted)
                counts["loot_tables"] += 1
            elif folder == "recipe" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                if obj.get("type", "") not in VANILLA_RECIPE_TYPES:
                    counts["recipes_skipped_serializer"] += 1
                    continue
                converted = convert_recipe_26(obj)
                if converted is None:
                    counts["recipes_skipped_external"] += 1
                    continue
                # Move self-contained slab recycling recipes out of foreign `create/` namespace.
                if ns == "create":
                    dest_rel = f"data/{MOD_ID}/recipe/recycling/{Path(name).name}"
                else:
                    dest_rel = name
                cc.write_json(MOD_DIR / dest_rel, converted)
                counts["recipes_kept"] += 1
            elif folder == "tags" and ns in TAG_NAMESPACES and name.endswith(".json"):
                # Skip tags referencing unregistered contraption entities or external stone sets.
                if name == "data/c/tags/entity_type/teleporting_not_supported.json":
                    continue
                if ns == "create" and "stone_types" in name:
                    continue
                obj = json.loads(z.read(name).decode("utf-8"))
                obj = soften_foreign_tag_refs(obj)
                cc.write_json(MOD_DIR / name, obj)
                counts["tags_copied"] += 1

        # 5b. Ensure creative tab title key exists in en_us.json
        en_us_path = MOD_DIR / "assets" / MOD_ID / "lang" / "en_us.json"
        if en_us_path.is_file():
            en_us = json.loads(en_us_path.read_text(encoding="utf-8"))
            if "itemGroup.bits_n_bobs.base" not in en_us:
                en_us["itemGroup.bits_n_bobs.base"] = "Create Bits 'n' Bobs"
                cc.write_json(en_us_path, en_us)

        # 6. Copy any license files from jar (or write attribution notice inside port & mod root)
        notice_text = (
            "Create Bits 'n' Bobs (bits_n_bobs-2.3.5.jar)\n"
            "License: MIT (declared in META-INF/neoforge.mods.toml)\n"
            "Authors: Cake, Kipti, NormalGuy, Astral, Spydnel\n"
            "Assets and compatible data extracted for unofficial Horizon 26.4.1 port.\n"
        )
        lics = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        if not lics:
            (PORT_DIR / "UPSTREAM-NOTICE").write_text(notice_text, encoding="utf-8")
        # Place attribution notice at mod root so cargo-horizon-mod packages it into .hmod.
        (MOD_DIR / "NOTICE").write_text(notice_text, encoding="utf-8")

    print(f"[PERMISSIVE_EXTRACT] {json.dumps(counts, indent=2)}")


if __name__ == "__main__":
    main()
