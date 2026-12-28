#!/usr/bin/env python3
"""Generate mod/assets and mod/data for AE2WTLib from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license, mari_023 & Ridanisaurus).
"""
from __future__ import annotations

import io
import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ae2wtlib-19.5.1.jar")
API_JAR_MEMBER = "META-INF/jarjar/de.mari_023.ae2wtlib_api-19.5.1.jar"
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["ae2wtlib", "ae2", "curios"]
ITEMS = [
    "magnet_card",
    "quantum_bridge_card",
    "wireless_pattern_access_terminal",
    "wireless_pattern_encoding_terminal",
    "wireless_universal_terminal",
]


def _ingredient_to_26_4(obj: object) -> object:
    """Convert MC 1.21.1 recipe ingredient objects to MC 26.4.1 bare-string form."""
    if isinstance(obj, dict):
        if "item" in obj and isinstance(obj["item"], str):
            return obj["item"]
        if "tag" in obj and isinstance(obj["tag"], str):
            t = obj["tag"]
            return t if t.startswith("#") else f"#{t}"
    if isinstance(obj, list):
        return [_ingredient_to_26_4(x) for x in obj]
    return obj


def _normalize_recipes(data_dir: Path) -> dict[str, int]:
    """Normalize extracted recipe JSONs to Horizon / MC 26.4.1 format."""
    stats = {"shaped": 0, "shapeless": 0, "combine": 0, "upgrade": 0, "other": 0}
    recipe_root = data_dir / "ae2wtlib" / "recipe"
    if not recipe_root.exists():
        return stats

    for path in sorted(recipe_root.rglob("*.json")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        doc = cc.strip_neoforge_conditions(doc)
        rtype = doc.get("type", "")
        if rtype == "minecraft:crafting_shaped":
            if "key" in doc and isinstance(doc["key"], dict):
                doc["key"] = {k: _ingredient_to_26_4(v) for k, v in doc["key"].items()}
            doc.setdefault("category", "misc")
            stats["shaped"] += 1
        elif rtype == "minecraft:crafting_shapeless":
            if "ingredients" in doc and isinstance(doc["ingredients"], list):
                doc["ingredients"] = [_ingredient_to_26_4(v) for v in doc["ingredients"]]
            doc.setdefault("category", "misc")
            stats["shapeless"] += 1
        elif rtype == "ae2wtlib:combine":
            if "terminalA" in doc:
                doc["terminalA"] = _ingredient_to_26_4(doc["terminalA"])
            if "terminalB" in doc:
                doc["terminalB"] = _ingredient_to_26_4(doc["terminalB"])
            stats["combine"] += 1
        elif rtype == "ae2wtlib:upgrade":
            if "terminal" in doc:
                doc["terminal"] = _ingredient_to_26_4(doc["terminal"])
            stats["upgrade"] += 1
        else:
            stats["other"] += 1
        cc.write_json(path, doc)
    return stats


def _merge_api_lang(jar_path: Path, mod_dir: Path) -> int:
    """Merge ae2wtlib_api lang keys (chat.ae2wtlib.*) into ae2wtlib lang files."""
    merged = 0
    with zipfile.ZipFile(jar_path) as outer:
        if API_JAR_MEMBER not in outer.namelist():
            return 0
        raw_api = outer.read(API_JAR_MEMBER)
    with zipfile.ZipFile(io.BytesIO(raw_api)) as api:
        for member in sorted(api.namelist()):
            if not (member.startswith("assets/ae2wtlib_api/lang/") and member.endswith(".json")):
                continue
            locale = Path(member).name
            target = mod_dir / "assets" / "ae2wtlib" / "lang" / locale
            api_keys = json.loads(api.read(member).decode("utf-8"))
            existing = {}
            if target.exists():
                existing = json.loads(target.read_text(encoding="utf-8"))
            for k, v in api_keys.items():
                if k not in existing:
                    existing[k] = v
                    merged += 1
            cc.write_json(target, existing)
    return merged


def main() -> None:
    # Clean previously generated content so reruns are deterministic.
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    recipes = _normalize_recipes(MOD_DIR / "data")
    merged_lang = _merge_api_lang(JAR_PATH, MOD_DIR)

    # Generate MC 26.4.1 item model definitions (assets/ae2wtlib/items/<id>.json).
    for item_id in ITEMS:
        cc.write_item_definition(MOD_DIR, "ae2wtlib", item_id)

    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    print(
        f"[PERMISSIVE] data={counts} assets={assets} "
        f"recipes={recipes} api_lang_merged={merged_lang} "
        f"item_defs={len(ITEMS)} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
