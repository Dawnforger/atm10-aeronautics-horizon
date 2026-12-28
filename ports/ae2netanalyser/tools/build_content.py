#!/usr/bin/env python3
"""Generate mod/assets and mod/data for AE2NetworkAnalyzer from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0)
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/AE2NetworkAnalyzer-1.21-2.1.5-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["ae2netanalyser", "ae2"]
ITEMS = ["network_analyser", "tick_analyser"]


def convert_recipe_26_4_1(recipe: dict) -> dict:
    """Convert a 1.21.1 crafting_shaped/shapeless recipe to Horizon 26.4.1 flat ingredient strings."""
    out = cc.strip_neoforge_conditions(recipe)

    def flat_ing(ing: object) -> object:
        if isinstance(ing, dict):
            if "item" in ing and isinstance(ing["item"], str):
                return ing["item"]
            if "tag" in ing and isinstance(ing["tag"], str):
                return f"#{ing['tag']}"
        if isinstance(ing, list):
            return [flat_ing(x) for x in ing]
        return ing

    if isinstance(out.get("key"), dict):
        out["key"] = {k: flat_ing(v) for k, v in out["key"].items()}
    if isinstance(out.get("ingredients"), list):
        out["ingredients"] = [flat_ing(v) for v in out["ingredients"]]
    return out


def convert_recipes() -> int:
    recipe_dir = MOD_DIR / "data" / "ae2netanalyser" / "recipe"
    converted = 0
    if not recipe_dir.is_dir():
        return 0
    for path in sorted(recipe_dir.rglob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        if isinstance(obj, dict) and obj.get("type", "").startswith("minecraft:crafting_"):
            cc.write_json(path, convert_recipe_26_4_1(obj))
            converted += 1
    return converted


def emit_horizon_declarations() -> None:
    # Horizon 26.4.1 item declarations (both tools are non-stackable single items).
    for item_id in ITEMS:
        cc.write_json(
            MOD_DIR / "data" / "ae2netanalyser" / "horizon" / "item" / f"{item_id}.json",
            {
                "template": "minecraft:paper",
                "max_stack_size": 1,
            },
        )
        # Horizon 26.4.1 item model definition referencing extracted 1.21.1 model.
        cc.write_item_definition(MOD_DIR, "ae2netanalyser", item_id)

    # Creative tab mirroring itemGroup.ae2netanalyser.
    cc.write_json(
        MOD_DIR / "data" / "ae2netanalyser" / "horizon" / "creative_tab" / "ae2netanalyser.json",
        {
            "title": "itemGroup.ae2netanalyser",
            "icon": "ae2netanalyser:network_analyser",
            "items": [f"ae2netanalyser:{item_id}" for item_id in ITEMS],
        },
    )


def main() -> None:
    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    recipes_converted = convert_recipes()
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    emit_horizon_declarations()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    print(
        f"[PERMISSIVE] data={counts} recipes_converted={recipes_converted} "
        f"assets={assets} items={len(ITEMS)} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
