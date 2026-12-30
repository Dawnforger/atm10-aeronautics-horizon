#!/usr/bin/env python3
"""Generate mod/assets and mod/data for IntegratedTerminals from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license, rubensworks / CyclopsMC).
Only emits files under our own `integratedterminals` namespace plus shared `c` tags;
never emits foreign mod namespaces (curios, cyclopscore, integrateddynamics,
integratedterminalscompat) or minecraft/atlases overrides.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/integratedterminals-1.21.1-neoforge-1.11.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "integratedterminals"
ASSET_POLICY = "PERMISSIVE_EXTRACT"

# Recipes that depend on absent parent mod `integrateddynamics` items or recipe types.
SKIP_RECIPES_MISSING_DEPS = {
    "data/integratedterminals/recipe/crafting/part_terminal_crafting_job.json",
    "data/integratedterminals/recipe/crafting/part_terminal_storage.json",
    "data/integratedterminals/recipe/crafting/terminal_storage_portable.json",
    "data/integratedterminals/recipe/drying_basin/chorus_glass.json",
    "data/integratedterminals/recipe/drying_basin/menril_glass.json",
    "data/integratedterminals/recipe/mechanical_drying_basin/chorus_glass.json",
    "data/integratedterminals/recipe/mechanical_drying_basin/menril_glass.json",
}

ALL_ITEMS = [
    "chorus_glass",
    "menril_glass",
    "part_terminal_storage",
    "part_terminal_crafting_job",
    "terminal_storage_portable",
]


def clean_generated_dirs() -> None:
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)
        p.mkdir(parents=True, exist_ok=True)


def write_horizon_definitions() -> None:
    # Chorus Glass: passable tinted glass (empty collision shape, exact BlockChorusGlassConfig$1 parity)
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "block" / "chorus_glass.json",
        {
            "template": "minecraft:tinted_glass",
            "item": True,
            "properties": {
                "hardness": 0.3,
                "explosion_resistance": 0.3,
                "sounds": "minecraft:glass",
                "requires_tool": False,
                "occludes": False,
            },
            "collision_shapes": {
                "default": []
            },
        },
    )

    # Menril Glass: illuminating tinted glass (light level 3, exact BlockMenrilGlassConfig parity)
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "block" / "menril_glass.json",
        {
            "template": "minecraft:tinted_glass",
            "item": True,
            "properties": {
                "hardness": 0.3,
                "explosion_resistance": 0.3,
                "light": 3,
                "sounds": "minecraft:glass",
                "requires_tool": False,
                "occludes": False,
            },
        },
    )

    # Storage Terminal & Crafting Job Terminal: 6-direction `facing` template (minecraft:end_rod)
    # with custom non-occluding terminal model geometry and stone sounds.
    for block_id in ("part_terminal_storage", "part_terminal_crafting_job"):
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json",
            {
                "template": "minecraft:end_rod",
                "item": True,
                "properties": {
                    "hardness": 1.0,
                    "explosion_resistance": 3.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": False,
                    "occludes": False,
                    "light": 0,
                },
                "shapes": {
                    "properties": ["facing"],
                    "values": {
                        "north": [[0.1875, 0.1875, 0.0, 0.8125, 0.8125, 0.1875]],
                        "south": [[0.1875, 0.1875, 0.8125, 0.8125, 0.8125, 1.0]],
                        "east": [[0.8125, 0.1875, 0.1875, 1.0, 0.8125, 0.8125]],
                        "west": [[0.0, 0.1875, 0.1875, 0.1875, 0.8125, 0.8125]],
                        "up": [[0.1875, 0.8125, 0.1875, 0.8125, 1.0, 0.8125]],
                        "down": [[0.1875, 0.0, 0.1875, 0.8125, 0.1875, 0.8125]],
                    },
                },
            },
        )

    # Portable Storage Terminal (max stack size 1, matches ItemTerminalStoragePortableConfig)
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "terminal_storage_portable.json",
        {
            "template": "minecraft:paper",
            "max_stack_size": 1,
        },
    )

    # Creative tab containing all 5 items
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": "itemGroup.integratedterminals",
            "icon": f"{NS}:part_terminal_storage",
            "items": [f"{NS}:{item}" for item in ALL_ITEMS],
        },
    )

    # Self-drop loot tables for all 4 blocks (MC 26.4.1 schema)
    for block_id in ("chorus_glass", "menril_glass", "part_terminal_storage", "part_terminal_crafting_job"):
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {
                            "type": "minecraft:survives_explosion"
                        },
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{block_id}",
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{block_id}",
            },
        )

    # Shared `c` tags for glass blocks (moved from upstream's misplaced data/integratedterminals/c/tags/)
    for tag_dir in ("block", "item"):
        cc.write_json(
            MOD_DIR / "data" / "c" / "tags" / tag_dir / "glass_blocks.json",
            {
                "replace": False,
                "values": [
                    f"{NS}:chorus_glass",
                    f"{NS}:menril_glass",
                ],
            },
        )

    # Item model definitions (26.4.1 `assets/<ns>/items/<id>.json`)
    for item_id in ALL_ITEMS:
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")


def extract_and_normalize_assets() -> int:
    copied = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if name == "assets/minecraft/atlases/blocks.json":
                dest = MOD_DIR / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(z.read(name))
                copied += 1
                continue
            if not name.startswith(f"assets/{NS}/") or name.endswith("/") or name.endswith(".gitkeep"):
                continue
            dest = MOD_DIR / name
            raw = z.read(name)
            if name == f"assets/{NS}/models/block/terminal.json":
                obj = json.loads(raw.decode("utf-8"))
                # Normalize missing integrateddynamics:block/part parent to vanilla block parent
                obj["parent"] = "minecraft:block/block"
                # Set particle sprite to #front so breaking particles don't fall back to missing texture
                textures = obj.setdefault("textures", {})
                textures.setdefault("particle", "#front")
                cc.write_json(dest, obj)
            elif name == f"assets/{NS}/models/item/terminal_storage_portable.json":
                obj = json.loads(raw.decode("utf-8"))
                # Normalize missing cyclopscore:item/flat parent to vanilla generated item parent
                obj["parent"] = "minecraft:item/generated"
                cc.write_json(dest, obj)
            elif name in (
                f"assets/{NS}/models/block/chorus_glass.json",
                f"assets/{NS}/models/block/menril_glass.json",
            ):
                obj = json.loads(raw.decode("utf-8"))
                if obj.get("parent") == "block/cube_all":
                    obj["parent"] = "minecraft:block/cube_all"
                cc.write_json(dest, obj)
            elif name.startswith(f"assets/{NS}/lang/") and name.endswith(".json"):
                obj = json.loads(raw.decode("utf-8"))
                # Horizon resolves block item names from block.<ns>.<id>; mirror upstream parttype.* keys.
                storage_name = obj.get(f"parttype.{NS}.terminal_storage")
                if storage_name and f"block.{NS}.part_terminal_storage" not in obj:
                    obj[f"block.{NS}.part_terminal_storage"] = storage_name
                crafting_name = obj.get(f"parttype.{NS}.terminal_crafting_job")
                if crafting_name and f"block.{NS}.part_terminal_crafting_job" not in obj:
                    obj[f"block.{NS}.part_terminal_crafting_job"] = crafting_name
                cc.write_json(dest, obj)
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
            copied += 1
    return copied


def extract_and_normalize_data() -> dict[str, int]:
    counts = {"copied": 0, "skipped_missing_deps": 0, "skipped_foreign_ns": 0}
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if not name.startswith("data/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns != NS:
                # Skip curios/integrateddynamics tags (do not declare foreign namespaces)
                counts["skipped_foreign_ns"] += 1
                continue
            if folder == "c":
                # Handled by write_horizon_definitions -> data/c/tags/{block,item}/glass_blocks.json
                continue
            if folder == "info":
                # CyclopsCore InfoBook XML; not consumed by Horizon
                counts["skipped_missing_deps"] += 1
                continue
            if name in SKIP_RECIPES_MISSING_DEPS:
                counts["skipped_missing_deps"] += 1
                continue
            if folder == "advancement":
                # Only keep advancements whose triggers & icons work without cyclopscore/integrateddynamics
                obj = json.loads(z.read(name).decode("utf-8"))
                if name == f"data/{NS}/advancement/storage_terminal/menril_glass.json":
                    # Remove reward pointing to skipped integrateddynamics-dependent recipe
                    obj.pop("rewards", None)
                    cc.write_json(MOD_DIR / name, obj)
                    counts["copied"] += 1
                elif name == f"data/{NS}/advancement/root.json":
                    # Remove missing integrateddynamics parent & dangling recipe rewards;
                    # MC 26.4.1 requires visible root advancements to specify a background sprite.
                    obj.pop("parent", None)
                    obj.pop("rewards", None)
                    obj["display"]["background"] = "minecraft:gui/advancements/backgrounds/stone"
                    obj["display"]["icon"]["id"] = f"{NS}:part_terminal_storage"
                    obj["criteria"]["criteria_0"]["conditions"]["items"] = [
                        {"items": [f"{NS}:menril_glass", f"{NS}:part_terminal_storage"]}
                    ]
                    cc.write_json(MOD_DIR / name, obj)
                    counts["copied"] += 1
                else:
                    counts["skipped_missing_deps"] += 1
                continue

            raw = z.read(name)
            dest = MOD_DIR / name
            if name.endswith(".json"):
                obj = json.loads(raw.decode("utf-8"))
                if isinstance(obj, dict):
                    obj = cc.strip_neoforge_conditions(obj)
                cc.write_json(dest, obj)
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
            counts["copied"] += 1
    return counts


def main() -> None:
    if ASSET_POLICY != "PERMISSIVE_EXTRACT":
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}.")
        return
    clean_generated_dirs()
    data_counts = extract_and_normalize_data()
    asset_count = extract_and_normalize_assets()
    write_horizon_definitions()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Bundle attribution files inside mod/ so cargo-horizon-mod packs them into the .hmod.
    for attr in ("NOTICE", "LICENSE", "LICENSE.txt", "LICENSE.md"):
        src = PORT_DIR / attr
        if src.is_file():
            shutil.copy2(src, MOD_DIR / attr)
    print(f"[PERMISSIVE] data={data_counts} assets={asset_count} licenses={licenses}")


if __name__ == "__main__":
    main()
