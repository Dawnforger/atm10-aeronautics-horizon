#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Shrink from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (upstream LGPL-3.0, Gigabit101).
Converts 1.21.1 recipe & item models to Horizon 26.4.1 format and adds
Horizon item/creative-tab/menu declarations.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/shrink-2.0.1.47-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["shrink"]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def convert_ingredient_26(val: object) -> object:
    """Convert a 1.21.1 recipe ingredient object to Horizon 26.4.1 flat string syntax."""
    if isinstance(val, dict):
        if "item" in val:
            return val["item"]
        if "tag" in val:
            tag = val["tag"]
            return tag if tag.startswith("#") else f"#{tag}"
    if isinstance(val, list):
        return [convert_ingredient_26(v) for v in val]
    return val


def convert_recipes(jar_path: Path, out_dir: Path) -> int:
    count = 0
    with zipfile.ZipFile(jar_path) as z:
        for name in z.namelist():
            if not (name.startswith("data/shrink/recipe/") and name.endswith(".json")):
                continue
            raw = json.loads(z.read(name).decode("utf-8"))
            if not cc.should_keep_neoforge_conditions(raw, {"minecraft", "shrink", "c"}):
                continue
            raw.pop("neoforge:conditions", None)
            if raw.get("type") == "minecraft:crafting_shaped" and "key" in raw:
                raw["key"] = {k: convert_ingredient_26(v) for k, v in raw["key"].items()}
            elif raw.get("type") == "minecraft:crafting_shapeless" and "ingredients" in raw:
                raw["ingredients"] = [convert_ingredient_26(v) for v in raw["ingredients"]]
            dest = out_dir / name
            write_json(dest, raw)
            count += 1
    return count


def build_horizon_data(mod_dir: Path) -> None:
    data = mod_dir / "data"
    # Item declarations (matching ModItems.java: stacksTo(1))
    write_json(
        data / "shrink" / "horizon" / "item" / "shrinking_device.json",
        {
            "template": "minecraft:iron_ingot",
            "max_stack_size": 1,
        },
    )
    write_json(
        data / "shrink" / "horizon" / "item" / "shrink_bottle.json",
        {
            "template": "minecraft:glass_bottle",
            "max_stack_size": 1,
        },
    )
    # Creative mode tab (matching ModItems.CREATIVE_TAB)
    write_json(
        data / "shrink" / "horizon" / "creative_tab" / "shrink.json",
        {
            "title": "itemGroup.shrink",
            "icon": "shrink:shrinking_device",
            "items": [
                "shrink:shrinking_device",
                "shrink:shrink_bottle",
            ],
        },
    )
    # Blockless menu declaration for the Personal Shrinking Device GUI.
    # Horizon 0342a42 requires slots in 1..=256; slot 0 is a locked placeholder (may_place=false).
    write_json(
        data / "shrink" / "horizon" / "menu" / "shrinking_device.json",
        {
            "slots": 1,
            "data_slots": 0,
        },
    )
    # Additive common tags so the recipe & deny check work standalone
    write_json(
        data / "c" / "tags" / "item" / "ender_pearls.json",
        {
            "replace": False,
            "values": ["minecraft:ender_pearl"],
        },
    )
    write_json(
        data / "c" / "tags" / "entity_type" / "capturing_not_supported.json",
        {
            "replace": False,
            "values": [],
        },
    )


def build_assets(jar_path: Path, mod_dir: Path) -> int:
    count = cc.extract_assets(jar_path, mod_dir, NAMESPACES)
    assets = mod_dir / "assets" / "shrink"

    # Rewrite 1.21 item model definitions to 26.4.1 `assets/shrink/items/*.json` format
    # (conditional `shrink:has_power` matching upstream's override predicate).
    write_json(
        assets / "items" / "shrinking_device.json",
        {
            "model": {
                "type": "minecraft:condition",
                "property": "shrink:has_power",
                "on_true": {
                    "type": "minecraft:model",
                    "model": "shrink:item/shrinking_device_powered",
                },
                "on_false": {
                    "type": "minecraft:model",
                    "model": "shrink:item/shrinking_device_unpowered",
                },
            }
        },
    )
    write_json(
        assets / "items" / "shrink_bottle.json",
        {
            "model": {
                "type": "minecraft:model",
                "model": "shrink:item/shrink_bottle",
            }
        },
    )

    # Remove legacy 1.21 `overrides` block from the geometry model so 26.4.1 doesn't warn/reject it
    dev_model = assets / "models" / "item" / "shrinking_device.json"
    if dev_model.is_file():
        write_json(
            dev_model,
            {
                "parent": "minecraft:item/generated",
                "textures": {
                    "layer0": "shrink:item/shrinking_device",
                },
            },
        )
    for variant in ("shrinking_device_powered.json", "shrinking_device_unpowered.json"):
        p = assets / "models" / "item" / variant
        if p.is_file():
            obj = json.loads(p.read_text(encoding="utf-8"))
            if obj.get("parent") == "item/generated":
                obj["parent"] = "minecraft:item/generated"
            write_json(p, obj)

    # Ensure lang file keeps all upstream keys cleanly
    lang_path = assets / "lang" / "en_us.json"
    if lang_path.is_file():
        lang = json.loads(lang_path.read_text(encoding="utf-8"))
    else:
        lang = {}
    lang.setdefault("item.shrink.shrinking_device", "Personal Shrinking Device")
    lang.setdefault("item.shrink.shrink_bottle", "Glass Bottle")
    lang.setdefault("itemGroup.shrink", "Shrink")
    lang.setdefault("item.mob_bottle.tooltip", "Contains : %s")
    lang.setdefault("item.mob_bottle.tooltip_empty", "Right-click on a shrunken entity with a glass bottle to capture")
    lang.setdefault("item.mob_bottle.tooltip_with_name", "Contains : %s (%s)")
    lang.setdefault("shrink.deny_shrink", "Blocked shrinking of entity due to deny tag")
    lang.setdefault("shrink.message.already_shrunk", "Unable to open while already shrunk")
    lang.setdefault("shrink.message.missing", "Shrink Attribute Missing")
    lang.setdefault("shrink.message.power", "Not enough power")
    lang.setdefault("shrink.gui.title", "Personal Shrinking Device")
    write_json(lang_path, lang)

    # Register item sprites in Horizon's blocks atlas so both powered and unpowered
    # device textures are guaranteed to resolve without missing-texture fallbacks.
    write_json(
        mod_dir / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {
                    "type": "minecraft:single",
                    "resource": "shrink:item/shrinking_device",
                },
                {
                    "type": "minecraft:single",
                    "resource": "shrink:item/shrinking_device_no_power",
                },
            ]
        },
    )

    return count


def main() -> None:
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)

    recipes = convert_recipes(JAR_PATH, MOD_DIR)
    build_horizon_data(MOD_DIR)
    assets = build_assets(JAR_PATH, MOD_DIR)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.is_file():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
    print(f"[PERMISSIVE_EXTRACT] recipes={recipes} assets={assets}")


if __name__ == "__main__":
    main()
