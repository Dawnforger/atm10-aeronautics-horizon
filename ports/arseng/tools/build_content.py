#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Ars Énergistique from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPLv3.0)
Source jar:   /home/dawn/Desktop/atm10A server files/mods/arseng-2.1.1-beta.jar
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/arseng-2.1.1-beta.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# Only extract our owned namespace ("arseng") plus allowed vanilla tags ("minecraft").
# Do NOT emit data/ars_nouveau/ because Horizon forbids two mods from owning `ars_nouveau`.
OWN_NAMESPACE = "arseng"

STANDALONE_ITEMS = [
    ("cable_source_acceptor", "minecraft:iron_ingot", 64),
    ("source_cell_housing", "minecraft:amethyst_shard", 64),
    ("source_storage_cell_1k", "minecraft:amethyst_shard", 1),
    ("source_storage_cell_4k", "minecraft:amethyst_shard", 1),
    ("source_storage_cell_16k", "minecraft:amethyst_shard", 1),
    ("source_storage_cell_64k", "minecraft:amethyst_shard", 1),
    ("source_storage_cell_256k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_1k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_4k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_16k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_64k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_256k", "minecraft:amethyst_shard", 1),
    ("source_p2p_tunnel", "minecraft:iron_ingot", 64),
    ("spell_p2p_tunnel", "minecraft:iron_ingot", 64),
]

ALL_ITEMS = ["me_source_jar", "source_acceptor"] + [item_id for item_id, _, _ in STANDALONE_ITEMS]

# Recipes whose types require external mods (`ae2`, `ars_nouveau`) are kept under
# data/arseng/compat_recipes/ so Horizon does not reject unregistered recipe types while
# preserving verbatim metadata for future cross-mod compatibility.
COMPAT_RECIPE_TYPES = {
    "ae2:storage_cell_disassembly",
    "ars_nouveau:enchanting_apparatus",
}


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_horizon_registries() -> dict[str, int]:
    hroot = MOD_DIR / "data" / OWN_NAMESPACE / "horizon"

    # 1. Blocks
    write_json(
        hroot / "block" / "me_source_jar.json",
        {
            "template": "minecraft:glass",
            "item": True,
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:glass",
                "requires_tool": False,
                "occludes": False,
            },
            "state_properties": {
                "facing": {
                    "type": "enum",
                    "values": ["north", "south", "east", "west"],
                },
                "waterlogged": {
                    "type": "boolean",
                },
            },
        },
    )
    write_json(
        hroot / "block" / "source_acceptor.json",
        {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 2.2,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:iron_block",
                "requires_tool": True,
            },
        },
    )

    # 2. Standalone items
    for item_id, template, max_stack in STANDALONE_ITEMS:
        decl: dict[str, object] = {"template": template}
        if max_stack != 64:
            decl["max_stack_size"] = max_stack
        write_json(hroot / "item" / f"{item_id}.json", decl)

    # 3. Creative tab
    write_json(
        hroot / "creative_tab" / "arseng.json",
        {
            "title": "itemGroup.arseng",
            "icon": "arseng:me_source_jar",
            "items": [f"arseng:{i}" for i in ALL_ITEMS],
        },
    )

    return {"blocks": 2, "items": len(STANDALONE_ITEMS), "creative_tabs": 1}


def write_client_item_defs() -> int:
    count = 0
    for item_id in ALL_ITEMS:
        write_json(
            MOD_DIR / "assets" / OWN_NAMESPACE / "items" / f"{item_id}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"arseng:item/{item_id}",
                }
            },
        )
        count += 1
    return count


def main() -> None:
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    counts = {
        "recipe_vanilla": 0,
        "recipe_compat": 0,
        "loot_table": 0,
        "tags": 0,
        "advancement": 0,
        "assets": 0,
        "skipped_ars_nouveau_tags": 0,
    }

    with zipfile.ZipFile(JAR_PATH, "r") as z:
        for info in z.infolist():
            name = info.filename
            if info.is_dir():
                continue

            # Extract owned assets verbatim (PERMISSIVE_EXTRACT, LGPLv3.0).
            if name.startswith(f"assets/{OWN_NAMESPACE}/"):
                out = MOD_DIR / name
                out.parent.mkdir(parents=True, exist_ok=True)
                out.write_bytes(z.read(name))
                counts["assets"] += 1
                continue

            # Skip foreign namespace tags (`ars_nouveau`) to avoid Horizon namespace collisions.
            if name.startswith("data/ars_nouveau/"):
                counts["skipped_ars_nouveau_tags"] += 1
                continue

            # Allow vanilla tag additions (`data/minecraft/tags/`).
            if name.startswith("data/minecraft/tags/") and name.endswith(".json"):
                out = MOD_DIR / name
                out.parent.mkdir(parents=True, exist_ok=True)
                out.write_bytes(z.read(name))
                counts["tags"] += 1
                continue

            # Extract owned data (`data/arseng/`).
            if name.startswith(f"data/{OWN_NAMESPACE}/") and name.endswith(".json"):
                raw = z.read(name).decode("utf-8")
                obj = json.loads(raw)
                if not cc.should_keep_neoforge_conditions(obj, {OWN_NAMESPACE, "minecraft"}):
                    continue
                obj.pop("neoforge:conditions", None)

                rel = name[len(f"data/{OWN_NAMESPACE}/") :]
                if rel.startswith("loot_table/"):
                    obj = cc.convert_loot_table(obj)
                    write_json(MOD_DIR / name, obj)
                    counts["loot_table"] += 1
                elif rel.startswith("recipe/"):
                    rtype = obj.get("type", "")
                    if rtype in COMPAT_RECIPE_TYPES:
                        # Preserve verbatim under compat_recipes/ for future AE2/Ars Nouveau link.
                        compat_name = f"data/{OWN_NAMESPACE}/compat_recipes/{rel[len('recipe/'):]}"
                        write_json(MOD_DIR / compat_name, obj)
                        counts["recipe_compat"] += 1
                    else:
                        write_json(MOD_DIR / name, obj)
                        counts["recipe_vanilla"] += 1
                elif rel.startswith("tags/"):
                    write_json(MOD_DIR / name, obj)
                    counts["tags"] += 1
                elif rel.startswith("advancement/"):
                    write_json(MOD_DIR / name, obj)
                    counts["advancement"] += 1
                else:
                    write_json(MOD_DIR / name, obj)

    reg_counts = write_horizon_registries()
    client_items = write_client_item_defs()
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    print(
        f"[PERMISSIVE_EXTRACT] registries={reg_counts} client_items={client_items} "
        f"data={counts}"
    )


if __name__ == "__main__":
    main()
