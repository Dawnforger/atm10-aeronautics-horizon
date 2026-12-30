#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Nature's Compass from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (CC BY-NC-SA 4.0)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/NaturesCompass-1.21.1-3.4.0-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["naturescompass"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"


def convert_recipes(mod_dir: Path) -> int:
    """Convert 1.21.1 recipes to Horizon 26.4.1 format."""
    recipe_dir = mod_dir / "data" / "naturescompass" / "recipe"
    recipe_dir.mkdir(parents=True, exist_ok=True)

    # Nature's Compass shaped recipe: 4x saplings, 4x logs, 1x compass
    cc.write_json(
        recipe_dir / "natures_compass.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "equipment",
            "group": "tools",
            "pattern": [
                "SLS",
                "LCL",
                "SLS",
            ],
            "key": {
                "S": "#minecraft:saplings",
                "L": "#minecraft:logs",
                "C": "minecraft:compass",
            },
            "result": {
                "id": "naturescompass:naturescompass",
            },
        },
    )

    # Repair recipe: compass + broken/used Nature's Compass
    cc.write_json(
        recipe_dir / "repair_natures_compass.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "equipment",
            "group": "tools",
            "ingredients": [
                "naturescompass:naturescompass",
                "minecraft:compass",
            ],
            "result": {
                "id": "naturescompass:naturescompass",
            },
        },
    )
    return 2


def write_compass_item_and_tab(mod_dir: Path) -> None:
    """Declare naturescompass:naturescompass item and its creative tab."""
    item_dir = mod_dir / "data" / "naturescompass" / "horizon" / "item"
    tab_dir = mod_dir / "data" / "naturescompass" / "horizon" / "creative_tab"

    cc.write_json(
        item_dir / "naturescompass.json",
        {
            "template": "minecraft:compass",
            "max_stack_size": 1,
        },
    )
    cc.write_json(
        tab_dir / "naturescompass.json",
        {
            "title": "item.naturescompass.naturescompass",
            "icon": "naturescompass:naturescompass",
            "items": ["naturescompass:naturescompass"],
        },
    )


def extract_minecraft_compasses_tag(jar_path: Path, mod_dir: Path) -> None:
    """Convert 1.21.1 `data/minecraft/tags/items/compasses.json` to 26.4.1 `tags/item/compasses.json`."""
    with zipfile.ZipFile(jar_path) as z:
        raw = json.loads(z.read("data/minecraft/tags/items/compasses.json").decode("utf-8"))
    cc.write_json(
        mod_dir / "data" / "minecraft" / "tags" / "item" / "compasses.json",
        {
            "replace": bool(raw.get("replace", False)),
            "values": raw.get("values", ["naturescompass:naturescompass"]),
        },
    )


def clean_lang_files(mod_dir: Path) -> None:
    """Strip duplicate `_comment` keys from extracted lang files for clean JSON."""
    lang_dir = mod_dir / "assets" / "naturescompass" / "lang"
    if not lang_dir.is_dir():
        return
    for p in sorted(lang_dir.glob("*.json")):
        data = json.loads(p.read_text(encoding="utf-8"))
        cleaned = {k: v for k, v in data.items() if not k.startswith("_comment")}
        cc.write_json(p, cleaned)


def build_compass_models(mod_dir: Path) -> None:
    """Ensure all 32 compass frame models exist and emit 26.4.1 range_dispatch item definition."""
    models_dir = mod_dir / "assets" / "naturescompass" / "models" / "item"
    models_dir.mkdir(parents=True, exist_ok=True)

    # Upstream jar ships textures 00..31 but omits model naturescompass_16.json.
    for i in range(32):
        model_path = models_dir / f"naturescompass_{i:02d}.json"
        if not model_path.exists():
            cc.write_json(
                model_path,
                {
                    "parent": "item/generated",
                    "textures": {
                        "layer0": f"naturescompass:item/naturescompass_{i:02d}",
                    },
                },
            )

    # Strip legacy 1.21.1 `overrides` from base item model.
    cc.write_json(
        models_dir / "naturescompass.json",
        {
            "parent": "item/generated",
            "textures": {
                "layer0": "naturescompass:item/naturescompass_16",
            },
        },
    )

    # Build 26.4.1 item model definition driven by custom `naturescompass:angle` range property.
    # Matches the exact thresholds from upstream `models/item/naturescompass.json` overrides.
    entries = [
        {"threshold": 0.0, "model": {"type": "minecraft:model", "model": "naturescompass:item/naturescompass_16"}},
    ]
    for step in range(1, 32):
        frame = (16 + step) % 32
        threshold = round((step - 0.5) / 32.0, 6)
        entries.append(
            {
                "threshold": threshold,
                "model": {
                    "type": "minecraft:model",
                    "model": f"naturescompass:item/naturescompass_{frame:02d}",
                },
            }
        )
    entries.append(
        {
            "threshold": 0.984375,
            "model": {"type": "minecraft:model", "model": "naturescompass:item/naturescompass_16"},
        }
    )

    # Keep only the registered item's range_dispatch definition under assets/naturescompass/items/.
    items_dir = mod_dir / "assets" / "naturescompass" / "items"
    if items_dir.is_dir():
        for stale in list(items_dir.glob("naturescompass_*.json")):
            stale.unlink()

    cc.write_json(
        items_dir / "naturescompass.json",
        {
            "model": {
                "type": "minecraft:range_dispatch",
                "property": "naturescompass:angle",
                "scale": 1.0,
                "fallback": {
                    "type": "minecraft:model",
                    "model": "naturescompass:item/naturescompass_16",
                },
                "entries": entries,
            }
        },
    )


def write_atlas_blocks_json(mod_dir: Path) -> None:
    """Register all 32 compass frame sprites in the Horizon blocks atlas."""
    sources = [
        {"type": "minecraft:single", "resource": f"naturescompass:item/naturescompass_{i:02d}"}
        for i in range(32)
    ]
    cc.write_json(
        mod_dir / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": sources},
    )


def fix_advancements(mod_dir: Path) -> int:
    """Convert extracted 1.21.1 recipe-unlock advancements to MC 26.4.1 schema."""
    adv_dir = mod_dir / "data" / "naturescompass" / "advancement"
    if not adv_dir.is_dir():
        return 0
    count = 0
    for path in sorted(adv_dir.rglob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        criteria = data.get("criteria", {})
        for crit in criteria.values():
            cond = crit.get("conditions", {})
            if crit.get("trigger") == "minecraft:recipe_unlocked" and "recipe" in cond:
                rec = cond.pop("recipe")
                cond["recipes"] = rec if isinstance(rec, list) else [rec]
            if crit.get("trigger") == "minecraft:inventory_changed":
                for pred in cond.get("items", []):
                    items = pred.get("items")
                    if isinstance(items, list) and len(items) == 1:
                        pred["items"] = items[0]
        cc.write_json(path, data)
        count += 1
    return count


def bundle_notice(port_dir: Path, mod_dir: Path) -> None:
    """Ensure PERMISSIVE_EXTRACT NOTICE attribution ships inside the packaged .hmod."""
    src = port_dir / "NOTICE"
    if src.is_file():
        shutil.copy2(src, mod_dir / "NOTICE")


def main() -> None:
    if ASSET_POLICY != "PERMISSIVE_EXTRACT":
        raise RuntimeError(f"Unexpected asset policy: {ASSET_POLICY}")

    # Start clean so stale files never linger.
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    bundle_notice(PORT_DIR, MOD_DIR)

    recipe_count = convert_recipes(MOD_DIR)
    adv_count = fix_advancements(MOD_DIR)
    write_compass_item_and_tab(MOD_DIR)
    extract_minecraft_compasses_tag(JAR_PATH, MOD_DIR)
    clean_lang_files(MOD_DIR)
    build_compass_models(MOD_DIR)
    write_atlas_blocks_json(MOD_DIR)

    print(
        f"[PERMISSIVE] data={counts} assets={assets} "
        f"converted_recipes={recipe_count} fixed_advancements={adv_count} "
        f"item_def=naturescompass:angle(32_frames) atlas=32_sprites notice=bundled"
    )


if __name__ == "__main__":
    main()
