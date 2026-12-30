#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Create: Coasters Simulated from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license)
- Extracts assets/simulatedcoasters/ (textures, models, blockstates, sounds, lang, particles).
- Fixes upstream Blockbench `#missing` faces in coaster_anchorpoint_shaft.json and
  coaster_cart_bottom.json and skips stray PNGs inside models/.
- Extracts data/minecraft/tags and emits MC 26.4.1-compliant block loot tables
  (integer `rolls`, no `bonus_rolls`, singular `condition: {"type": ...}`).
- Generates Horizon 26.4.1 data/simulatedcoasters/horizon/{block,item}/*.json with exact
  state_properties and default_state matching upstream bytecode and blockstates.
- Generates Horizon 26.4.1 assets/simulatedcoasters/items/*.json definitions.
- Keeps the pure-vanilla red_balloon recipe verbatim and emits vanilla-ingredient fallback
  crafting recipes for coaster_anchorpoint, coaster_cart, rivet, and coaster_track because
  Create items/sequenced_assembly are absent in standalone Horizon 26.4.1.
- Copies root NOTICE into mod/NOTICE so `cargo-horizon-mod build` bundles it inside `.hmod`.
- Deliberately omits foreign `data/create/` namespace and Sable-only data folders
  (`floating_materials`, `physics_block_properties`) to prevent addon namespace collisions.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/simulatedcoasters-0.1.5.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"

NS = "simulatedcoasters"
ASSET_NAMESPACES = [NS]
# Never emit foreign mod namespaces like `create` — only our own + `minecraft` tags.
DATA_NAMESPACES = [NS, "minecraft"]

# Exact block declarations matching SimulatedCoastersBlocks.java and *Block.defaultProperties().
# NOTE: `"sounds"` MUST be a real block ID (e.g. "minecraft:netherite_block", "minecraft:white_wool").
HORIZON_BLOCKS: dict[str, dict] = {
    "coaster_anchorpoint": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:netherite_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "facing": {
                "type": "enum",
                "values": ["up", "down", "north", "south", "west", "east"],
            },
            "chain_lift_shaft": {"type": "boolean"},
            "track_connected": {"type": "boolean"},
        },
        "default_state": {
            "facing": "up",
            "chain_lift_shaft": "false",
            "track_connected": "false",
        },
    },
    "coaster_cart": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:netherite_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "snap_engaged": {"type": "boolean"},
        },
        "default_state": {
            "snap_engaged": "false",
        },
    },
    "coaster_track_material": {
        "template": "minecraft:iron_block",
        "item": False,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:netherite_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "shape": {"type": "enum", "values": ["zo"]},
            "turn": {"type": "boolean"},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {
            "shape": "zo",
            "turn": "false",
            "waterlogged": "false",
        },
    },
    "red_balloon": {
        "template": "minecraft:red_wool",
        "item": True,
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:white_wool",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "rivet": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:netherite_block",
            "requires_tool": True,
            "occludes": False,
        },
        "state_properties": {
            "facing": {
                "type": "enum",
                "values": ["up", "down", "north", "south", "west", "east"],
            },
        },
        "default_state": {
            "facing": "up",
        },
    },
}

# Blocks with self-drop MC 26.4.1 loot tables (coaster_track_material is virtual/no item).
LOOT_TABLE_BLOCKS = [
    "coaster_anchorpoint",
    "coaster_cart",
    "red_balloon",
    "rivet",
]

# Standalone non-block items (block items are generated by `"item": true` above).
HORIZON_ITEMS: dict[str, dict] = {
    "coaster_track": {
        "template": "minecraft:iron_ingot",
    },
    "incomplete_coaster_track": {
        "template": "minecraft:iron_ingot",
    },
}

ALL_ITEM_IDS = [
    "coaster_anchorpoint",
    "coaster_cart",
    "coaster_track",
    "incomplete_coaster_track",
    "red_balloon",
    "rivet",
]

# Vanilla fallback recipes replacing Create-ingredient / create:sequenced_assembly recipes.
# red_balloon uses pure vanilla ingredients (flattened to MC 26.4.1 string format).
VANILLA_FALLBACK_RECIPES: dict[str, dict] = {
    "coaster_anchorpoint": {
        "type": "minecraft:crafting_shaped",
        "category": "building",
        "key": {
            "G": "minecraft:iron_bars",
            "I": "minecraft:iron_block",
        },
        "pattern": ["G", "I"],
        "result": {"count": 2, "id": "simulatedcoasters:coaster_anchorpoint"},
    },
    "coaster_cart": {
        "type": "minecraft:crafting_shaped",
        "category": "building",
        "key": {
            "H": "minecraft:iron_chain",
            "I": "minecraft:iron_block",
            "K": "minecraft:dried_kelp",
            "W": "#minecraft:wooden_slabs",
        },
        "pattern": [" W ", "KIK", "KHK"],
        "result": {"count": 1, "id": "simulatedcoasters:coaster_cart"},
    },
    "rivet": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "P": "minecraft:heavy_weighted_pressure_plate",
            "N": "minecraft:iron_nugget",
        },
        "pattern": ["P", "N"],
        "result": {"count": 1, "id": "simulatedcoasters:rivet"},
    },
    "coaster_track": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "B": "minecraft:iron_bars",
            "N": "minecraft:iron_nugget",
        },
        "pattern": ["N N", "BBB"],
        "result": {"count": 1, "id": "simulatedcoasters:coaster_track"},
    },
    "red_balloon": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "W": "minecraft:red_wool",
            "S": "minecraft:string",
            "N": "minecraft:iron_nugget",
        },
        "pattern": ["W", "S", "N"],
        "result": {"count": 1, "id": "simulatedcoasters:red_balloon"},
    },
}

# Upstream Blockbench models contain `#missing` on hidden/zero-thickness faces.
MODEL_MISSING_FIXES: dict[str, str] = {
    f"assets/{NS}/models/block/coaster_anchorpoint_shaft.json": "#3",
    f"assets/{NS}/models/block/coaster_cart_bottom.json": "#4",
}


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def extract_clean_assets() -> int:
    """Extract assets/simulatedcoasters/, dropping unused Flywheel shaders / .bak / .obj / ponder."""
    copied = 0
    skip_suffixes = (".bak", ".obj", ".mtl")
    skip_dirs = (
        f"assets/{NS}/flywheel/",
        f"assets/{NS}/ponder/",
    )
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if not name.startswith(f"assets/{NS}/") or name.endswith("/"):
                continue
            if name.startswith(skip_dirs) or name.endswith(skip_suffixes):
                continue
            # Skip stray PNG textures placed inside models/ directory.
            if name.startswith(f"assets/{NS}/models/") and name.endswith(".png"):
                continue
            dest = MOD_DIR / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            raw = z.read(name)
            if name.startswith(f"assets/{NS}/models/") and name.endswith(".json"):
                if b"neoforge:obj" in raw:
                    continue
                raw = raw.replace(
                    b"create:block/industrial_iron_block",
                    b"minecraft:block/iron_block",
                )
                if name in MODEL_MISSING_FIXES:
                    replacement = MODEL_MISSING_FIXES[name].encode("ascii")
                    raw = raw.replace(b'"#missing"', b'"' + replacement + b'"')
            dest.write_bytes(raw)
            copied += 1
    return copied


def normalize_blockstates() -> None:
    """Ensure coaster_track_material blockstate covers all declared state combinations."""
    variants = {}
    for turn in ("false", "true"):
        for waterlogged in ("false", "true"):
            variants[f"shape=zo,turn={turn},waterlogged={waterlogged}"] = {
                "model": f"{NS}:block/coaster_track_material"
            }
    cc.write_json(
        ASSETS_DIR / NS / "blockstates" / "coaster_track_material.json",
        {"variants": variants},
    )


def write_item_definitions() -> None:
    for item_id in ALL_ITEM_IDS:
        model_id = (
            f"{NS}:block/coaster_cart"
            if item_id == "coaster_cart"
            else f"{NS}:item/{item_id}"
        )
        cc.write_item_definition(MOD_DIR, NS, item_id, model_id)


def write_horizon_declarations() -> None:
    for block_id, spec in HORIZON_BLOCKS.items():
        cc.write_json(DATA_DIR / NS / "horizon" / "block" / f"{block_id}.json", spec)
    for item_id, spec in HORIZON_ITEMS.items():
        cc.write_json(DATA_DIR / NS / "horizon" / "item" / f"{item_id}.json", spec)


def write_mc26_loot_tables() -> None:
    """Write exact MC 26.4.1 block loot tables (int rolls, no bonus_rolls, singular condition)."""
    lt_dir = DATA_DIR / NS / "loot_table" / "blocks"
    clean_dir(lt_dir)
    for block_id in LOOT_TABLE_BLOCKS:
        cc.write_json(
            lt_dir / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {
                            "type": "minecraft:survives_explosion",
                        },
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{block_id}",
                            }
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"{NS}:blocks/{block_id}",
            },
        )


def write_fallback_recipes() -> None:
    for recipe_id, recipe in VANILLA_FALLBACK_RECIPES.items():
        cc.write_json(DATA_DIR / NS / "recipe" / f"{recipe_id}.json", recipe)
    # Remove sequenced_assembly directory if extracted
    seq_dir = DATA_DIR / NS / "recipe" / "sequenced_assembly"
    if seq_dir.exists():
        shutil.rmtree(seq_dir)


def sync_notice() -> None:
    """Bundle root NOTICE inside mod/NOTICE so cargo-horizon-mod packs it at .hmod root."""
    src = PORT_DIR / "NOTICE"
    if src.exists():
        shutil.copy2(src, MOD_DIR / "NOTICE")


def main() -> None:
    clean_dir(DATA_DIR)
    clean_dir(ASSETS_DIR)

    # Extract tags only; loot tables & recipes are emitted cleanly in MC 26.4.1 schema below.
    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        DATA_NAMESPACES,
        available_namespaces={"minecraft", NS},
        convert_loot=False,
        allowed_folders={"tags"},
        skip_recipe_types={"create:sequenced_assembly"},
    )
    write_mc26_loot_tables()
    write_fallback_recipes()

    # Keep only simulatedcoasters namespace in data + minecraft tags (never data/create/).
    create_dir = DATA_DIR / "create"
    if create_dir.exists():
        shutil.rmtree(create_dir)

    write_horizon_declarations()

    assets = extract_clean_assets()
    normalize_blockstates()
    write_item_definitions()
    sync_notice()

    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    print(
        f"[PERMISSIVE_EXTRACT] data={counts} loot_tables={len(LOOT_TABLE_BLOCKS)} "
        f"fallback_recipes={len(VANILLA_FALLBACK_RECIPES)} blocks={len(HORIZON_BLOCKS)} "
        f"items={len(ALL_ITEM_IDS)} assets={assets} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
