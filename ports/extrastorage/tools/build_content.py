#!/usr/bin/env python3
"""Generate mod/assets and mod/data for ExtraStorage from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (GNU AGPLv3)
Converts assets and data to Horizon 26.4.1 format and declares all 14 blocks,
18 standalone items, and creative tab under data/extrastorage/horizon/.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ExtraStorage-1.21.1-5.1.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_NAMESPACES = ["extrastorage"]
# Horizon 0342a42 forbids writing files under foreign namespaces (carryon, mekanism,
# refinedstorage) without claiming ownership in `namespaces = [...]`, which would collide
# with those mods in ATM10A. Keep strictly `extrastorage` and document the 46 compat tags in gaps.
DATA_NAMESPACES = ["extrastorage"]

ITEM_STORAGE_TIERS = ["256k", "1024k", "4096k", "16384k"]
FLUID_STORAGE_TIERS = ["16384b_fluid", "65536b_fluid", "262144b_fluid", "1048576b_fluid"]
CRAFTER_TIERS = ["iron_crafter", "gold_crafter", "diamond_crafter", "netherite_crafter"]
CABLE_BLOCKS = ["advanced_exporter", "advanced_importer"]
STORAGE_BLOCKS = [f"block_{t}" for t in ITEM_STORAGE_TIERS + FLUID_STORAGE_TIERS]
ALL_BLOCKS = CRAFTER_TIERS + CABLE_BLOCKS + STORAGE_BLOCKS

DISKS = [f"disk_{t}" for t in ITEM_STORAGE_TIERS + FLUID_STORAGE_TIERS]
PARTS = [f"storagepart_{t}" for t in ITEM_STORAGE_TIERS + FLUID_STORAGE_TIERS]
PROCESSORS = ["raw_neural_processor", "neural_processor"]
ALL_ITEMS = PROCESSORS + DISKS + PARTS
DIRECTIONS = ["north", "east", "south", "west", "up", "down"]


# Rewrite ExtraStorage self-tags under refinedstorage: namespace to direct item ids
# since foreign tag files cannot be shipped without claiming namespace ownership.
RS_SELF_TAG_REMAP = {
    "#refinedstorage:parts/items/256k": "extrastorage:storagepart_256k",
    "#refinedstorage:parts/items/1024k": "extrastorage:storagepart_1024k",
    "#refinedstorage:parts/items/4096k": "extrastorage:storagepart_4096k",
    "#refinedstorage:parts/items/16384k": "extrastorage:storagepart_16384k",
    "#refinedstorage:parts/fluids/16384b": "extrastorage:storagepart_16384b_fluid",
    "#refinedstorage:parts/fluids/65536b": "extrastorage:storagepart_65536b_fluid",
    "#refinedstorage:parts/fluids/262144b": "extrastorage:storagepart_262144b_fluid",
    "#refinedstorage:parts/fluids/1048576b": "extrastorage:storagepart_1048576b_fluid",
}


def _convert_ingredient_26(ing):
    """Convert 1.21.1 ingredient object(s) to MC 26.4.1 flat format."""
    if isinstance(ing, str):
        return RS_SELF_TAG_REMAP.get(ing, ing)
    if isinstance(ing, list):
        return [_convert_ingredient_26(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            tag = f"#{ing['tag']}"
            return RS_SELF_TAG_REMAP.get(tag, tag)
    return ing


def normalize_recipes_26(data_dir: Path) -> int:
    """Convert vanilla recipe JSONs to MC 26.4.1 flat ingredient syntax."""
    recipe_root = data_dir / "extrastorage" / "recipe"
    if not recipe_root.exists():
        return 0
    count = 0
    for path in sorted(recipe_root.rglob("*.json")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        rtype = doc.get("type", "")
        if rtype == "extrastorage:upgrade_recipe":
            # Custom recipe serializer handled natively in Rust (UpgradeRecipeKind).
            # Keep original schema intact for native decoder.
            count += 1
            continue
        if rtype == "minecraft:crafting_shaped" and isinstance(doc.get("key"), dict):
            doc["key"] = {k: _convert_ingredient_26(v) for k, v in doc["key"].items()}
        elif rtype == "minecraft:crafting_shapeless" and isinstance(doc.get("ingredients"), list):
            doc["ingredients"] = [_convert_ingredient_26(x) for x in doc["ingredients"]]
        elif rtype in ("minecraft:smelting", "minecraft:blasting", "minecraft:smoking", "minecraft:campfire_cooking"):
            if "ingredient" in doc:
                doc["ingredient"] = _convert_ingredient_26(doc["ingredient"])
        path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
        count += 1
    return count


def _strip_custom_loot_functions(node):
    """Remove non-vanilla loot functions (handled natively by Rust loot_drops hook)."""
    if isinstance(node, list):
        return [_strip_custom_loot_functions(x) for x in node]
    if isinstance(node, dict):
        out = {}
        for k, v in node.items():
            if k == "functions" and isinstance(v, list):
                kept = [
                    _strip_custom_loot_functions(fn)
                    for fn in v
                    if not (isinstance(fn, dict) and fn.get("function", "").startswith("extrastorage:"))
                ]
                if kept:
                    out[k] = kept
            else:
                out[k] = _strip_custom_loot_functions(v)
        return out
    return node


def normalize_loot_tables(data_dir: Path) -> int:
    loot_root = data_dir / "extrastorage" / "loot_table"
    if not loot_root.exists():
        return 0
    count = 0
    for path in sorted(loot_root.rglob("*.json")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        cleaned = _strip_custom_loot_functions(doc)
        path.write_text(json.dumps(cleaned, indent=2) + "\n", encoding="utf-8")
        count += 1
    return count


def write_horizon_declarations(data_dir: Path) -> tuple[int, int]:
    """Emit data/extrastorage/horizon/{block,item,creative_tab}/ definitions."""
    horizon = data_dir / "extrastorage" / "horizon"
    block_dir = horizon / "block"
    item_dir = horizon / "item"
    tab_dir = horizon / "creative_tab"
    block_dir.mkdir(parents=True, exist_ok=True)
    item_dir.mkdir(parents=True, exist_ok=True)
    tab_dir.mkdir(parents=True, exist_ok=True)

    for b in CRAFTER_TIERS:
        spec = {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 3.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
            },
            "state_properties": {
                "direction": {"type": "enum", "values": DIRECTIONS},
                "active": {"type": "boolean"},
            },
            "default_state": {
                "direction": "north",
                "active": "false",
            },
        }
        (block_dir / f"{b}.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    for b in CABLE_BLOCKS:
        spec = {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 1.5,
                "sounds": "minecraft:stone",
                "requires_tool": False,
                "occludes": False,
            },
            "state_properties": {
                "direction": {"type": "enum", "values": DIRECTIONS},
            },
            "default_state": {
                "direction": "north",
            },
        }
        (block_dir / f"{b}.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    for b in STORAGE_BLOCKS:
        spec = {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 3.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
            },
        }
        (block_dir / f"{b}.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    for item in ALL_ITEMS:
        spec = {"template": "minecraft:iron_ingot"}
        (item_dir / f"{item}.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    tab_items = [f"extrastorage:{x}" for x in (CRAFTER_TIERS + CABLE_BLOCKS + STORAGE_BLOCKS + ALL_ITEMS)]
    tab = {
        "title": "itemGroup.extrastorage.extrastorage",
        "icon": "extrastorage:iron_crafter",
        "items": tab_items,
    }
    (tab_dir / "extrastorage.json").write_text(json.dumps(tab, indent=2) + "\n", encoding="utf-8")
    return len(ALL_BLOCKS), len(ALL_ITEMS)


def _cutout_cube_model(emissive: bool) -> dict:
    """Self-contained replacement for refinedstorage:block/{emissive_,}sides_cutout."""
    shade = not emissive
    overlay_faces = {
        "north": {"texture": "#cutout_north", "cullface": "north"},
        "south": {"texture": "#cutout_south", "cullface": "south"},
        "west": {"texture": "#cutout_west", "cullface": "west"},
        "east": {"texture": "#cutout_east", "cullface": "east"},
        "up": {"texture": "#cutout_up", "cullface": "up"},
        "down": {"texture": "#cutout_down", "cullface": "down"},
    }
    if emissive:
        for face in overlay_faces.values():
            face["shade"] = False
            face["light_emission"] = 15
    return {
        "parent": "minecraft:block/block",
        "elements": [
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": {
                    "north": {"texture": "#north", "cullface": "north"},
                    "south": {"texture": "#south", "cullface": "south"},
                    "west": {"texture": "#west", "cullface": "west"},
                    "east": {"texture": "#east", "cullface": "east"},
                    "up": {"texture": "#up", "cullface": "up"},
                    "down": {"texture": "#down", "cullface": "down"},
                },
            },
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "shade": shade,
                "faces": overlay_faces,
            },
        ],
    }


def make_assets_self_contained(assets_dir: Path) -> None:
    """Replace external refinedstorage: model/texture refs with self-contained assets."""
    es = assets_dir / "extrastorage"
    block_models = es / "models" / "block"
    block_models.mkdir(parents=True, exist_ok=True)

    (block_models / "emissive_sides_cutout.json").write_text(
        json.dumps(_cutout_cube_model(emissive=True), indent=2) + "\n", encoding="utf-8"
    )
    (block_models / "sides_cutout.json").write_text(
        json.dumps(_cutout_cube_model(emissive=False), indent=2) + "\n", encoding="utf-8"
    )
    cable_core = {
        "textures": {"cable": "extrastorage:block/cable_part_border"},
        "elements": [
            {
                "from": [6, 6, 6],
                "to": [10, 10, 10],
                "faces": {
                    "north": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "east": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "south": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "west": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "up": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "down": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                },
            }
        ],
    }
    (block_models / "cable_core.json").write_text(
        json.dumps(cable_core, indent=2) + "\n", encoding="utf-8"
    )

    for path in (es / "models" / "block" / "crafter").glob("*.json"):
        txt = path.read_text(encoding="utf-8")
        txt = txt.replace("refinedstorage:block/emissive_sides_cutout", "extrastorage:block/emissive_sides_cutout")
        txt = txt.replace("refinedstorage:block/sides_cutout", "extrastorage:block/sides_cutout")
        path.write_text(txt, encoding="utf-8")

    for name in ("advanced_importer.json", "advanced_exporter.json"):
        bs_path = es / "blockstates" / name
        if bs_path.exists():
            txt = bs_path.read_text(encoding="utf-8")
            txt = txt.replace("refinedstorage:block/cable/gray", "extrastorage:block/cable_core")
            bs_path.write_text(txt, encoding="utf-8")
        item_model = es / "models" / "item" / name
        if item_model.exists():
            txt = item_model.read_text(encoding="utf-8")
            txt = txt.replace("refinedstorage:block/cable/gray", "extrastorage:block/cable_part_border")
            item_model.write_text(txt, encoding="utf-8")

    # MC 26.4.1 item model definitions (assets/extrastorage/items/<id>.json)
    items_def_dir = es / "items"
    items_def_dir.mkdir(parents=True, exist_ok=True)
    for item_id in ALL_BLOCKS + ALL_ITEMS:
        definition = {
            "model": {
                "type": "minecraft:model",
                "model": f"extrastorage:item/{item_id}",
            }
        }
        (items_def_dir / f"{item_id}.json").write_text(
            json.dumps(definition, indent=2) + "\n", encoding="utf-8"
        )

    # Ensure creative tab title is present in en_us.json
    en_us = es / "lang" / "en_us.json"
    if en_us.exists():
        lang = json.loads(en_us.read_text(encoding="utf-8"))
        lang.setdefault("itemGroup.extrastorage.extrastorage", "ExtraStorage")
        en_us.write_text(json.dumps(lang, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def main() -> None:
    import shutil

    # Start clean so stale foreign-namespace directories from previous runs are removed.
    for sub in ("data", "assets"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, DATA_NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, ASSET_NAMESPACES)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # Remove legacy duplicate `advancements/` dir (1.20 name alongside 1.21 `advancement/`)
    legacy_adv = MOD_DIR / "data" / "extrastorage" / "advancements"
    if legacy_adv.exists():
        shutil.rmtree(legacy_adv)

    data_dir = MOD_DIR / "data"
    assets_dir = MOD_DIR / "assets"

    n_recipes = normalize_recipes_26(data_dir)
    n_loot = normalize_loot_tables(data_dir)
    n_blocks, n_items = write_horizon_declarations(data_dir)
    make_assets_self_contained(assets_dir)

    print(
        f"[PERMISSIVE] data={counts} assets={assets} "
        f"recipes={n_recipes} loot={n_loot} declared_blocks={n_blocks} declared_items={n_items}"
    )


if __name__ == "__main__":
    main()
