#!/usr/bin/env python3
"""Generate mod/assets and mod/data for MEGA Cells from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPLv3.0)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/megacells-4.11.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "megacells"

# Foreign mod namespaces that are NOT present in standalone Horizon 26.4.1.
# We NEVER emit files under these namespaces or ship recipes referencing them.
FOREIGN_MOD_PREFIXES = (
    "ae2:",
    "mekanism:",
    "appmek:",
    "ars_nouveau:",
    "arseng:",
    "botania:",
    "appbot:",
    "appliede:",
    "industrialforegoing:",
    "experienceobelisk:",
    "appliedsoul:",
    "appflux:",
    "appex:",
    "ae2wtlib:",
    "projecte:",
    "mysticalagriculture:",
)

# Exact block hardness/explosion_resistance extracted from MEGABlocks.class bytecode.
# Note: Horizon 26.4.1 `sounds` MUST be a real block ID (e.g. "minecraft:iron_block"),
# NOT a sound-group name like "minecraft:iron_block".
BLOCKS: dict[str, dict] = {
    "sky_steel_block": {"hardness": 5.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "sky_bronze_block": {"hardness": 5.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "sky_osmium_block": {"hardness": 7.5, "resistance": 24.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "mega_energy_cell": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "mega_crafting_unit": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "mega_crafting_accelerator": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "1m_crafting_storage": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "4m_crafting_storage": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "16m_crafting_storage": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "64m_crafting_storage": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "256m_crafting_storage": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "mega_crafting_monitor": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "mega_interface": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "mega_pattern_provider": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
    "mega_emc_interface": {"hardness": 3.0, "resistance": 12.0, "requires_tool": True, "sounds": "minecraft:iron_block"},
}

# Mapping from block id -> static unformed model id inside megacells namespace.
BLOCK_MODELS: dict[str, str] = {
    "sky_steel_block": "megacells:block/sky_steel_block",
    "sky_bronze_block": "megacells:block/sky_bronze_block",
    "sky_osmium_block": "megacells:block/sky_osmium_block",
    "mega_energy_cell": "megacells:block/mega_energy_cell_0",
    "mega_crafting_unit": "megacells:block/crafting/unit",
    "mega_crafting_accelerator": "megacells:block/crafting/accelerator",
    "1m_crafting_storage": "megacells:block/crafting/1m_storage",
    "4m_crafting_storage": "megacells:block/crafting/4m_storage",
    "16m_crafting_storage": "megacells:block/crafting/16m_storage",
    "64m_crafting_storage": "megacells:block/crafting/64m_storage",
    "256m_crafting_storage": "megacells:block/crafting/256m_storage",
    "mega_crafting_monitor": "megacells:block/crafting/monitor",
    "mega_interface": "megacells:block/mega_interface",
    "mega_pattern_provider": "megacells:block/mega_pattern_provider",
    "mega_emc_interface": "megacells:block/mega_emc_interface",
}

# AE2-parented part item models rewritten to clean standalone minecraft:item/generated models
# using the mod's own extracted textures (zero foreign namespace references).
PART_ITEM_TEXTURES: dict[str, str] = {
    "cable_mega_interface": "megacells:part/mega_interface",
    "cable_mega_pattern_provider": "megacells:part/mega_pattern_provider",
    "cable_mega_emc_interface": "megacells:part/mega_emc_interface",
    "cell_dock": "megacells:part/cell_dock",
    "decompression_module": "megacells:part/decompression_module",
}

# Items that stack to 1 (storage cells, portable cells, press, workbench).
UNSTACKABLE_SUBSTRINGS = (
    "_storage_cell_",
    "portable_",
    "bulk_item_cell",
    "radioactive_chemical_cell",
    "accumulation_processor_press",
)

# Preferred creative tab ordering (core first, then integration cells).
CORE_ITEM_ORDER = [
    "sky_steel_ingot",
    "sky_bronze_ingot",
    "sky_osmium_ingot",
    "sky_steel_block",
    "sky_bronze_block",
    "sky_osmium_block",
    "accumulation_processor_press",
    "printed_accumulation_processor",
    "accumulation_processor",
    "mega_energy_cell",
    "mega_crafting_unit",
    "mega_crafting_accelerator",
    "1m_crafting_storage",
    "4m_crafting_storage",
    "16m_crafting_storage",
    "64m_crafting_storage",
    "256m_crafting_storage",
    "mega_crafting_monitor",
    "mega_interface",
    "cable_mega_interface",
    "mega_pattern_provider",
    "cable_mega_pattern_provider",
    "mega_emc_interface",
    "cable_mega_emc_interface",
    "cell_dock",
    "decompression_module",
    "portable_cell_workbench",
    "greater_energy_card",
    "compression_card",
    "mega_item_cell_housing",
    "mega_fluid_cell_housing",
    "cell_component_1m",
    "cell_component_4m",
    "cell_component_16m",
    "cell_component_64m",
    "cell_component_256m",
    "bulk_cell_component",
    "bulk_item_cell",
    "radioactive_cell_component",
    "radioactive_chemical_cell",
]


def normalize_ingredient(ing: object) -> object:
    """Convert 1.21.1 object ingredients ({item:...}/{tag:...}) to 26.4.1 string form."""
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return ing["item"]
        if "tag" in ing and len(ing) == 1:
            return f"#{ing['tag']}"
    return ing


def normalize_recipe(recipe: dict) -> dict:
    """Normalize a crafting_shaped / crafting_shapeless recipe for Horizon 26.4.1."""
    out = cc.strip_neoforge_conditions(recipe)
    rtype = out.get("type")
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: normalize_ingredient(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [normalize_ingredient(v) for v in out["ingredients"]]
    return out


def recipe_has_foreign_ref(recipe: dict) -> bool:
    conds = recipe.get("neoforge:conditions", [])
    if isinstance(conds, list):
        for c in conds:
            if isinstance(c, dict) and c.get("type") in ("neoforge:mod_loaded", "forge:mod_loaded"):
                return True
    cleaned = cc.strip_neoforge_conditions(recipe)
    blob = json.dumps(cleaned)
    return any(prefix in blob for prefix in FOREIGN_MOD_PREFIXES)


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)


def main() -> None:
    assets_out = MOD_DIR / "assets"
    data_out = MOD_DIR / "data"
    clean_dir(assets_out)
    clean_dir(data_out)

    # 1. Extract assets/megacells/ (textures, models, lang; skip ae2guide docs).
    extracted_assets = 0
    item_ids: list[str] = []
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith(f"assets/{NS}/") or name.endswith("/"):
                continue
            if "/ae2guide/" in name or "/blockstates/" in name or "/models/part/" in name:
                continue
            if name.startswith(f"assets/{NS}/models/item/") and name.endswith(".json"):
                item_ids.append(Path(name).stem)

            rel = Path(name)
            dest = MOD_DIR / rel

            # Skip empty AE2 dynamic-baked *_formed.json models.
            if name.startswith(f"assets/{NS}/models/block/crafting/") and name.endswith("_formed.json"):
                continue

            if name.endswith(".json") and name.startswith(f"assets/{NS}/models/item/"):
                stem = Path(name).stem
                if stem in PART_ITEM_TEXTURES:
                    cc.write_json(
                        dest,
                        {
                            "parent": "minecraft:item/generated",
                            "textures": {"layer0": PART_ITEM_TEXTURES[stem]},
                        },
                    )
                else:
                    model = json.loads(z.read(name).decode("utf-8"))
                    # Strip AE2-only tinted LED/screen overlay layers (ae2:item/*)
                    tex = model.get("textures")
                    if isinstance(tex, dict):
                        cleaned_tex = {
                            k: v for k, v in tex.items() if isinstance(v, str) and not v.startswith("ae2:")
                        }
                        # Re-index layers cleanly if needed (layer0 stays layer0)
                        model["textures"] = cleaned_tex
                    if model.get("parent") == "item/generated":
                        model["parent"] = "minecraft:item/generated"
                    model.pop("overrides", None)
                    cc.write_json(dest, model)
                extracted_assets += 1
                continue

            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(z.read(name))
            extracted_assets += 1

    non_block_items = sorted(i for i in item_ids if i not in BLOCKS)
    block_ids = sorted(BLOCKS.keys())

    # 2. Write normalized blockstates matching the registered Horizon block properties (none).
    for bid in block_ids:
        cc.write_json(
            assets_out / NS / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": BLOCK_MODELS[bid]}}},
        )

    # 3. Write Horizon 26.4.1 item model definitions (assets/megacells/items/<id>.json).
    for bid in block_ids:
        cc.write_item_definition(MOD_DIR, NS, bid, BLOCK_MODELS[bid])
    for iid in non_block_items:
        cc.write_item_definition(MOD_DIR, NS, iid, f"{NS}:item/{iid}")

    # 4. Write Horizon block declarations (data/megacells/horizon/block/<id>.json).
    for bid, props in BLOCKS.items():
        cc.write_json(
            data_out / NS / "horizon" / "block" / f"{bid}.json",
            {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": props["hardness"],
                    "explosion_resistance": props["resistance"],
                    "requires_tool": props["requires_tool"],
                    "sounds": props["sounds"],
                },
            },
        )

    # 5. Write Horizon item declarations (data/megacells/horizon/item/<id>.json).
    for iid in non_block_items:
        decl: dict = {"template": "minecraft:iron_ingot"}
        if any(sub in iid for sub in UNSTACKABLE_SUBSTRINGS):
            decl["max_stack_size"] = 1
        cc.write_json(data_out / NS / "horizon" / "item" / f"{iid}.json", decl)

    # 6. Write creative tab containing all 110 blocks & items.
    all_tab_items: list[str] = []
    seen: set[str] = set()
    for x in CORE_ITEM_ORDER + sorted(set(block_ids + non_block_items)):
        if x not in seen and (x in BLOCKS or x in non_block_items):
            seen.add(x)
            all_tab_items.append(f"{NS}:{x}")
    cc.write_json(
        data_out / NS / "horizon" / "creative_tab" / "megacells.json",
        {
            "title": "gui.megacells.ModName",
            "icon": f"{NS}:cell_component_256m",
            "items": all_tab_items,
        },
    )

    # 7. Extract Horizon-safe data: loot_table, tags (megacells, c, minecraft), cleaned data_maps,
    #    and Horizon-safe minecraft:crafting_shaped / crafting_shapeless recipes.
    loot_count = 0
    tag_count = 0
    recipe_kept = 0
    recipe_skipped = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            # Strictly skip ae2 and any other foreign namespace.
            if ns not in (NS, "c", "minecraft"):
                continue
            if ns == NS and folder == "loot_table":
                obj = json.loads(z.read(name).decode("utf-8"))
                obj = cc.convert_loot_table(obj)
                cc.write_json(MOD_DIR / name, obj)
                loot_count += 1
            elif folder == "tags":
                obj = json.loads(z.read(name).decode("utf-8"))
                obj = cc.strip_neoforge_conditions(obj)
                cc.write_json(MOD_DIR / name, obj)
                tag_count += 1
            elif ns == NS and folder == "recipe":
                obj = json.loads(z.read(name).decode("utf-8"))
                rtype = obj.get("type", "")
                if rtype not in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless"):
                    recipe_skipped += 1
                    continue
                if recipe_has_foreign_ref(obj):
                    recipe_skipped += 1
                    continue
                cc.write_json(MOD_DIR / name, normalize_recipe(obj))
                recipe_kept += 1
            elif ns == NS and folder == "data_maps":
                obj = json.loads(z.read(name).decode("utf-8"))
                # Strip conditional entries referencing absent mods
                if isinstance(obj.get("values"), dict):
                    obj["values"] = {
                        k: v
                        for k, v in obj["values"].items()
                        if not (isinstance(v, dict) and "neoforge:conditions" in v)
                    }
                obj.pop("remove", None)
                cc.write_json(MOD_DIR / name, obj)

    # 8. Preserve upstream LGPLv3.0 license attribution.
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # 9. Add a couple of clean lang entries for Horizon-native commands/messages.
    en_us_path = assets_out / NS / "lang" / "en_us.json"
    en_us = json.loads(en_us_path.read_text(encoding="utf-8"))
    en_us["itemGroup.megacells.megacells"] = "MEGA Cells"
    cc.write_json(en_us_path, en_us)

    print(
        f"[PERMISSIVE] blocks={len(block_ids)} items={len(non_block_items)} "
        f"assets={extracted_assets} loot={loot_count} tags={tag_count} "
        f"recipes_kept={recipe_kept} recipes_skipped={recipe_skipped} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
