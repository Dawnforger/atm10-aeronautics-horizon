#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Refined Storage - Mekanism Integration from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license — upstream attribution preserved in NOTICE and UPSTREAM-*).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/refinedstorage-mekanism-integration-1.2.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "refinedstorage_mekanism_integration"
NAMESPACES = [NS]

# Exact tiers from com.refinedmods.refinedstorage.mekanism.storage.ChemicalStorageVariant
TIERS = [
    "64b",
    "256b",
    "1024b",
    "8192b",
    "creative",
]

PART_TIERS = ["64b", "256b", "1024b", "8192b"]

BLOCKS = [f"{tier}_chemical_storage_block" for tier in TIERS]
DISKS = [f"{tier}_chemical_storage_disk" for tier in TIERS]
PARTS = [f"{tier}_chemical_storage_part" for tier in PART_TIERS]
ALL_ITEMS = PARTS + DISKS + BLOCKS

# Valid lower-tier upgrade sources matching StorageContainerUpgradeRecipe
UPGRADE_SOURCES = {
    "256b": ["64b"],
    "1024b": ["64b", "256b"],
    "8192b": ["64b", "256b", "1024b"],
}

# Exact block properties from com.refinedmods.refinedstorage.common.content.BlockConstants.PROPERTIES:
#   BlockBehaviour.Properties.of().strength(2.0f, 6.0f).sound(SoundType.STONE)
# Exact item properties from ChemicalStorageBlockBlockItem / ChemicalStorageDiskItem:
#   Item.Properties.stacksTo(1).fireResistant()
FIRE_RESISTANT = {"types": "#minecraft:is_fire"}


def clean_generated_dirs() -> None:
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)
        p.mkdir(parents=True, exist_ok=True)


def write_horizon_declarations() -> dict[str, int]:
    counts = {"blocks": 0, "items": 0, "item_defs": 0, "creative_tabs": 0}

    # 5 chemical storage blocks (item: true, stack 1, fire resistant via components)
    for block_id in BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json",
            {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": False,
                    "occludes": True,
                },
                "components": {
                    "minecraft:max_stack_size": 1,
                    "minecraft:damage_resistant": FIRE_RESISTANT,
                },
            },
        )
        cc.write_item_definition(MOD_DIR, NS, block_id, f"{NS}:item/{block_id}")
        counts["blocks"] += 1
        counts["item_defs"] += 1

    # 5 chemical storage disks (stack 1, fire resistant)
    for disk_id in DISKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{disk_id}.json",
            {
                "template": "minecraft:iron_ingot",
                "max_stack_size": 1,
                "components": {
                    "minecraft:damage_resistant": FIRE_RESISTANT,
                },
            },
        )
        cc.write_item_definition(MOD_DIR, NS, disk_id, f"{NS}:item/{disk_id}")
        counts["items"] += 1
        counts["item_defs"] += 1

    # 4 chemical storage parts (stack 64)
    for part_id in PARTS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{part_id}.json",
            {
                "template": "minecraft:iron_ingot",
                "max_stack_size": 64,
            },
        )
        cc.write_item_definition(MOD_DIR, NS, part_id, f"{NS}:item/{part_id}")
        counts["items"] += 1
        counts["item_defs"] += 1

    # Creative tab containing all 14 mod items
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "main.json",
        {
            "title": f"itemGroup.{NS}.main",
            "icon": f"{NS}:64b_chemical_storage_disk",
            "items": [f"{NS}:{item_id}" for item_id in ALL_ITEMS],
        },
    )
    counts["creative_tabs"] += 1
    return counts


def patch_lang_files() -> None:
    en_us_path = MOD_DIR / "assets" / NS / "lang" / "en_us.json"
    if not en_us_path.exists():
        return
    lang = json.loads(en_us_path.read_text(encoding="utf-8"))
    lang[f"itemGroup.{NS}.main"] = "RS - Mekanism Integration"
    lang[f"item.{NS}.64b_chemical_storage_block"] = "64B Chemical Storage Block"
    lang[f"item.{NS}.256b_chemical_storage_block"] = "256B Chemical Storage Block"
    lang[f"item.{NS}.1024b_chemical_storage_block"] = "1024B Chemical Storage Block"
    lang[f"item.{NS}.8192b_chemical_storage_block"] = "8192B Chemical Storage Block"
    lang[f"item.{NS}.creative_chemical_storage_block"] = "Creative Chemical Storage Block"
    cc.write_json(en_us_path, lang)


def convert_loot_tables() -> int:
    """Replace foreign `refinedstorage:storage_block` loot function with Horizon-native `copy_components`."""
    loot_dir = MOD_DIR / "data" / NS / "loot_table" / "blocks"
    if not loot_dir.exists():
        return 0
    converted = 0
    for path in sorted(loot_dir.glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        for pool in data.get("pools", []):
            for entry in pool.get("entries", []):
                new_funcs = []
                for fn in entry.get("functions", []):
                    if fn.get("function") == "refinedstorage:storage_block":
                        continue
                    if fn.get("function") == "minecraft:copy_components":
                        inc = list(fn.get("include", []))
                        for comp in ("minecraft:custom_name", "minecraft:custom_data"):
                            if comp not in inc:
                                inc.append(comp)
                        fn = dict(fn)
                        fn["include"] = inc
                    new_funcs.append(fn)
                entry["functions"] = new_funcs
        cc.write_json(path, data)
        converted += 1
    return converted


def convert_advancements() -> int:
    """Remove absent foreign parent `refinedstorage:drives` so the advancement loads cleanly."""
    adv_dir = MOD_DIR / "data" / NS / "advancement"
    if not adv_dir.exists():
        return 0
    converted = 0
    for path in sorted(adv_dir.glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        parent = data.get("parent", "")
        if isinstance(parent, str) and parent.startswith(("refinedstorage:", "mekanism:")):
            data.pop("parent", None)
        cc.write_json(path, data)
        converted += 1
    return converted


def convert_upgrade_recipes() -> int:
    """Convert custom RS upgrade recipes into Horizon/vanilla `minecraft:crafting_shapeless` recipes.

    Runtime `prepare_item_craft_result` preserves stored chemical contents when upgrading.
    """
    recipe_dir = MOD_DIR / "data" / NS / "recipe"
    if not recipe_dir.exists():
        return 0
    converted = 0
    for path in sorted(recipe_dir.glob("*_upgrade.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        rtype = data.get("type")
        target = data.get("to")
        if rtype not in (
            f"{NS}:chemical_storage_disk_upgrade",
            f"{NS}:chemical_storage_block_upgrade",
        ):
            continue
        if target not in UPGRADE_SOURCES:
            path.unlink(missing_ok=True)
            continue
        kind = "disk" if rtype.endswith("disk_upgrade") else "block"
        sources = UPGRADE_SOURCES[target]
        # Replace the single custom-serializer recipe with one standard shapeless recipe
        # referencing our exact lower-tier source container(s) and target storage part.
        # Note: in MC 1.21+ / 26.4.1, shapeless ingredients accept either a string item ID
        # or a list of string item IDs (tag/alternative ingredient). We keep the direct
        # previous-tier recipe at the original filename and emit older-tier aliases so
        # every valid upgrade path from StorageContainerUpgradeRecipe works out of the box.
        path.unlink(missing_ok=True)
        for src in sources:
            out_path = recipe_dir / f"{target}_chemical_storage_{kind}_upgrade_from_{src}.json"
            cc.write_json(
                out_path,
                {
                    "type": "minecraft:crafting_shapeless",
                    "category": "misc",
                    "ingredients": [
                        f"{NS}:{src}_chemical_storage_{kind}",
                        f"{NS}:{target}_chemical_storage_part",
                    ],
                    "result": {
                        "id": f"{NS}:{target}_chemical_storage_{kind}",
                        "count": 1,
                    },
                },
            )
            converted += 1
    return converted


def normalize_minecraft_pickaxe_tag() -> None:
    """Copy `data/minecraft/tags/block/mineable/pickaxe.json` with `replace: false`."""
    rel = "data/minecraft/tags/block/mineable/pickaxe.json"
    with zipfile.ZipFile(JAR_PATH) as z:
        if rel not in z.namelist():
            return
        data = json.loads(z.read(rel).decode("utf-8"))
    data["replace"] = False
    cc.write_json(MOD_DIR / rel, data)


def convert_vanilla_recipes() -> dict[str, int]:
    """Normalize recipe ingredient dicts for MC 26.4.1 format and strip absent-mod-only entries.

    Horizon 26.4.1 uses MC 1.21.2+/26.4.1 flat ingredient syntax (`"K": "item"` / `"K": "#tag"`).
    All recipes whose ingredients belong exclusively to `refinedstorage_mekanism_integration` or
    `minecraft` stay runnable directly; recipes that reference absent parent mods (`refinedstorage:*`,
    `mekanism:*`, or unpopulated `c:*` tags) are still converted cleanly to Horizon format so they
    work as soon as those mods/tags are present.
    """
    recipe_dir = MOD_DIR / "data" / NS / "recipe"
    stats = {"normalized": 0}
    if not recipe_dir.exists():
        return stats

    def norm_ing(ing: object) -> object:
        if isinstance(ing, dict):
            if "item" in ing and len(ing) == 1:
                return ing["item"]
            if "tag" in ing and len(ing) == 1:
                t = ing["tag"]
                return t if t.startswith("#") else f"#{t}"
        return ing

    for path in sorted(recipe_dir.glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        rtype = data.get("type")
        if rtype == "minecraft:crafting_shaped" and "key" in data:
            data["key"] = {k: norm_ing(v) for k, v in data["key"].items()}
            cc.write_json(path, data)
            stats["normalized"] += 1
        elif rtype == "minecraft:crafting_shapeless" and "ingredients" in data:
            data["ingredients"] = [norm_ing(v) for v in data["ingredients"]]
            cc.write_json(path, data)
            stats["normalized"] += 1
    return stats


def main() -> None:
    clean_generated_dirs()
    data_counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    asset_count = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    normalize_minecraft_pickaxe_tag()
    horizon_counts = write_horizon_declarations()
    patch_lang_files()
    loot_converted = convert_loot_tables()
    adv_converted = convert_advancements()
    upgrade_recipes = convert_upgrade_recipes()
    recipe_stats = convert_vanilla_recipes()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    print(
        f"[PERMISSIVE] data={data_counts} assets={asset_count} "
        f"horizon={horizon_counts} loot_converted={loot_converted} "
        f"adv_converted={adv_converted} upgrade_recipes={upgrade_recipes} "
        f"recipes={recipe_stats} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
