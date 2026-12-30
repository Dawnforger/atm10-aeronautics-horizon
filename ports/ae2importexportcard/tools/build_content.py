#!/usr/bin/env python3
"""Generate mod/assets and mod/data for AE2 Import Export Card from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license).
"""
import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/ae2importexportcard-1.21.1-1.9.1.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
OPT_DATA_DIR = PORT_DIR / "optional_data" / "ae2"
NAMESPACES = ['ae2importexportcard']
ASSET_POLICY = 'PERMISSIVE_EXTRACT'

MOD_ID = "ae2importexportcard"
ITEMS = [
    "import_card",
    "export_card",
    "block_picker_card",
]


def convert_recipe_to_26_4_1(recipe: dict) -> dict:
    """Convert an MC 1.21.1 shaped recipe JSON to MC 26.4.1 flat-string format."""
    out: dict = {
        "type": recipe.get("type", "minecraft:crafting_shaped"),
        "category": recipe.get("category", "misc"),
    }
    if "key" in recipe and isinstance(recipe["key"], dict):
        new_key = {}
        for sym, ing in recipe["key"].items():
            if isinstance(ing, dict):
                if "item" in ing:
                    new_key[sym] = ing["item"]
                elif "tag" in ing:
                    new_key[sym] = "#" + ing["tag"]
                else:
                    new_key[sym] = ing
            else:
                new_key[sym] = ing
        out["key"] = new_key
    if "pattern" in recipe:
        out["pattern"] = recipe["pattern"]
    if "result" in recipe:
        out["result"] = recipe["result"]
    return out


def fix_item_models_and_atlas() -> None:
    """Ensure MC 26.4.1 model parents are namespaced and textures are listed in blocks atlas."""
    models_dir = MOD_DIR / "assets" / MOD_ID / "models" / "item"
    for item_id in ITEMS:
        p = models_dir / f"{item_id}.json"
        if not p.is_file():
            continue
        data = json.loads(p.read_text(encoding="utf-8"))
        if data.get("parent") == "item/generated":
            data["parent"] = "minecraft:item/generated"
        p.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")

    atlas_sources = [
        {"type": "minecraft:single", "resource": f"{MOD_ID}:item/{item_id}"}
        for item_id in ITEMS
    ]
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": atlas_sources},
    )


def stage_ae2_gated_recipes() -> int:
    """Move AE2-dependent recipes out of active data/ into optional_data/ae2/.

    At runtime `Hooks::data_pack_files` emits MC 26.4.1 recipes + recipe advancements
    only when `ae2` is loaded, preventing standalone invalid-data-file errors.
    """
    active_recipe_dir = MOD_DIR / "data" / MOD_ID / "recipe"
    staged_recipe_dir = OPT_DATA_DIR / "data" / MOD_ID / "recipe"
    if staged_recipe_dir.exists():
        shutil.rmtree(staged_recipe_dir)
    moved = 0
    if active_recipe_dir.is_dir():
        for src in sorted(active_recipe_dir.glob("*.json")):
            raw = json.loads(src.read_text(encoding="utf-8"))
            converted = convert_recipe_to_26_4_1(raw)
            cc.write_json(staged_recipe_dir / src.name, converted)
            src.unlink()
            moved += 1
        try:
            active_recipe_dir.rmdir()
        except OSError:
            pass
    return moved


def emit_horizon_items_and_tab() -> None:
    """Emit Horizon 26.4.1 data-driven item declarations, creative tab, and item model defs."""
    for item_id in ITEMS:
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "horizon" / "item" / f"{item_id}.json",
            {
                "template": "minecraft:paper",
                "max_stack_size": 1,
            },
        )
        cc.write_item_definition(MOD_DIR, MOD_ID, item_id)

    cc.write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / "ae2importexportcard_tab.json",
        {
            "title": "itemGroup.ae2importexportcard",
            "icon": f"{MOD_ID}:import_card",
            "items": [f"{MOD_ID}:{item_id}" for item_id in ITEMS],
        },
    )


def copy_notice_into_mod() -> None:
    """Ensure PERMISSIVE_EXTRACT NOTICE attribution ships inside the packaged .hmod."""
    src = PORT_DIR / "NOTICE"
    if src.is_file():
        shutil.copy2(src, MOD_DIR / "NOTICE")


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        emit_horizon_items_and_tab()
        fix_item_models_and_atlas()
        staged = stage_ae2_gated_recipes()
        licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        copy_notice_into_mod()
        print(f"[PERMISSIVE] data={counts} assets={assets} items={len(ITEMS)} staged_ae2_recipes={staged} licenses={licenses}")
    else:
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}. Use cc.stage_use_jar() if external layer needed.")


if __name__ == "__main__":
    main()
