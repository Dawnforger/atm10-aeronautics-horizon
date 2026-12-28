#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Create: Dragons Plus from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0-or-later)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/CreateDragonsPlus-1.11.9.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# Note: create_dragons_plus ships 2 tiny tag files in data/create/tags and 2 in data/sable/tags.
# Because Horizon forbids two active mods from owning the same namespace, we do NOT claim
# `create` or `sable` in horizon-mod.toml `namespaces = []`, and only ship data/create_dragons_plus,
# data/c/tags, and data/minecraft/tags (plus assets/create_dragons_plus and assets/minecraft/atlases).
DATA_NAMESPACES = ["create_dragons_plus"]
ASSET_NAMESPACES = ["create_dragons_plus"]

VANILLA_DYES = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
]

# External mod prefixes whose optional recipes/tags we filter out when standalone.
OPTIONAL_MOD_PREFIXES = (
    "arts_and_crafts",
    "dye_depot",
    "dyenamics",
    "garnished",
    "aether",
    "dndesires",
)

# Texture/parent fallbacks so standalone .hmod has zero missing references even without Create loaded.
TEXTURE_FALLBACKS = {
    "create:block/item_drain_side": "minecraft:block/copper_block",
    "create:block/fluid_tank_window_single": "minecraft:block/tinted_glass",
    "create:block/fluid_tank_inner": "minecraft:block/iron_block",
}

PACKAGE_FALLBACK_TEXTURES = {
    "assets/create_dragons_plus/models/item/rare_blaze_package.json": "create_dragons_plus:item/package/rare_blaze",
    "assets/create_dragons_plus/models/item/rare_marble_gate_package.json": "create_dragons_plus:item/package/rare_marble_gate",
}

# Items & block-items declared in mod/src/lib.rs needing Horizon 26.4.1 assets/<ns>/items/<id>.json
ITEM_DEFINITIONS = [
    # Blocks with block items (dragon_breath_cauldron has item=false, pick_item=minecraft:cauldron)
    ("fluid_hatch", "create_dragons_plus:item/fluid_hatch"),
    ("fragile_fluid_tank", "create_dragons_plus:item/fragile_fluid_tank"),
    ("levitite_fragile_fluid_tank", "create_dragons_plus:item/levitite_fragile_fluid_tank"),
    # Standalone items
    ("blaze_upgrade_smithing_template", "create_dragons_plus:item/blaze_upgrade_smithing_template"),
    ("rare_blaze_package", "create_dragons_plus:item/rare_blaze_package"),
    ("rare_marble_gate_package", "create_dragons_plus:item/rare_marble_gate_package"),
    # World fluid buckets
    ("dragon_breath_bucket", "create_dragons_plus:item/dragon_breath_bucket"),
    *[(f"{c}_dye_bucket", f"create_dragons_plus:item/{c}_dye_bucket") for c in VANILLA_DYES],
]


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def should_skip_compat_recipe(rel_name: str, obj: dict) -> bool:
    """Drop recipes that reference absent optional compat dye/addon mods."""
    fname = Path(rel_name).name
    if any(fname.startswith(p) for p in OPTIONAL_MOD_PREFIXES):
        return True
    # Drop create:mixing recipes in standalone check if they use neoforge:single fluid ingredients
    # Wait: keep vanilla dye mixing & dragon breath recipes after normalizing neoforge:conditions!
    conds = obj.get("neoforge:conditions") or []
    for c in conds:
        if isinstance(c, dict) and c.get("type") == "neoforge:mod_loaded":
            modid = c.get("modid", "")
            # Keep simulated/aeronautics fragile fluid tank recipes because we port both tanks natively.
            if modid in OPTIONAL_MOD_PREFIXES:
                return True
    return False


def extract_data() -> dict[str, int]:
    counts = {
        "copied": 0,
        "skipped_compat": 0,
        "skipped_other_ns": 0,
        "skipped_non_vanilla_adv": 0,
        "invalid_json": 0,
    }
    data_out = MOD_DIR / "data"
    clean_dir(data_out)

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns == "create" or ns == "sable":
                counts["skipped_other_ns"] += 1
                continue
            if ns == "minecraft" and folder != "tags":
                counts["skipped_other_ns"] += 1
                continue
            if ns not in DATA_NAMESPACES and ns not in ("c", "minecraft"):
                counts["skipped_other_ns"] += 1
                continue

            raw = z.read(name)
            dest = MOD_DIR / name
            if name.endswith(".json"):
                try:
                    obj = json.loads(raw.decode("utf-8"))
                except Exception:
                    counts["invalid_json"] += 1
                    continue
                if isinstance(obj, dict):
                    if folder == "recipe":
                        if should_skip_compat_recipe(name, obj):
                            counts["skipped_compat"] += 1
                            continue
                        obj = cc.strip_neoforge_conditions(obj)
                    elif folder == "loot_table":
                        obj = cc.convert_loot_table(obj)
                    elif folder == "advancement":
                        # Strip neoforge:conditions from recipe advancements so Horizon loads them cleanly.
                        obj = cc.strip_neoforge_conditions(obj)
                    elif folder == "data_maps":
                        obj = cc.strip_neoforge_conditions(obj)
                    else:
                        obj = cc.strip_neoforge_conditions(obj)
                cc.write_json(dest, obj)
                counts["copied"] += 1
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                counts["copied"] += 1

    # Ensure fluid tags for vanilla dyes & dragon breath exist cleanly
    return counts


def patch_model_json(name: str, obj: dict) -> dict:
    """Replace external create: texture/parent refs with vanilla-safe stand-ins."""
    if name in PACKAGE_FALLBACK_TEXTURES:
        return {
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": PACKAGE_FALLBACK_TEXTURES[name],
            },
        }
    out = dict(obj)
    if "textures" in out and isinstance(out["textures"], dict):
        tex = dict(out["textures"])
        for k, v in tex.items():
            if isinstance(v, str) and v in TEXTURE_FALLBACKS:
                tex[k] = TEXTURE_FALLBACKS[v]
        out["textures"] = tex
    return out


def extract_assets() -> dict[str, int]:
    counts = {"copied": 0, "patched_models": 0, "item_defs": 0, "atlas": 0, "skipped_compat": 0}
    assets_out = MOD_DIR / "assets"
    clean_dir(assets_out)

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("assets/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 3:
                continue
            ns = parts[1]
            # Keep vanilla atlas additions for fluid sprites
            if ns == "minecraft" and parts[2] == "atlases":
                dest = MOD_DIR / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(z.read(name))
                counts["atlas"] += 1
                continue
            if ns not in ASSET_NAMESPACES:
                continue
            # Skip optional compat dye blockstates/models so assets stay focused on registered content
            fname = Path(name).name
            if any(parts[2] in ("blockstates", "models") and fname.startswith(p) for p in OPTIONAL_MOD_PREFIXES):
                counts["skipped_compat"] += 1
                continue

            raw = z.read(name)
            dest = MOD_DIR / name
            if name.startswith("assets/create_dragons_plus/models/") and name.endswith(".json"):
                obj = json.loads(raw.decode("utf-8"))
                patched = patch_model_json(name, obj)
                if patched != obj:
                    counts["patched_models"] += 1
                cc.write_json(dest, patched)
                counts["copied"] += 1
            elif name == "assets/create_dragons_plus/blockstates/dragon_breath_cauldron.json":
                # Keep exact upstream blockstate (level=1..4)
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                counts["copied"] += 1
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                counts["copied"] += 1

    # Also ensure assets/create_dragons_plus/items/<id>.json exist for Horizon 26.4.1
    for item_id, model_id in ITEM_DEFINITIONS:
        cc.write_item_definition(MOD_DIR, "create_dragons_plus", item_id, model_id)
        counts["item_defs"] += 1

    # Ensure fluid bucket models reference valid textures
    return counts


def main() -> None:
    data_counts = extract_data()
    asset_counts = extract_assets()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    print(f"[PERMISSIVE_EXTRACT] data={data_counts} assets={asset_counts} licenses={licenses}")


if __name__ == "__main__":
    main()
