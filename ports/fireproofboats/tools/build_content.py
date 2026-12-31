#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content data and original assets for Fireproof Boats.

Asset policy: CLEAN_ROOM_ORIGINAL
- Zero [[jar]] dependencies; never reads or copies upstream jar contents.
- Writes clean-room item declarations, recipes, textures, models, item selector JSONs, and lang.
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

BOAT_ITEMS = [
    ("crimson_boat", "minecraft:oak_boat", "minecraft:crimson_planks", None, "ingot", "crimson"),
    ("crimson_chest_boat", "minecraft:oak_chest_boat", None, "fireproofboats:crimson_boat", "chest", "crimson"),
    ("warped_boat", "minecraft:oak_boat", "minecraft:warped_planks", None, "ingot", "warped"),
    ("warped_chest_boat", "minecraft:oak_chest_boat", None, "fireproofboats:warped_boat", "chest", "warped"),
]


def main() -> None:
    data_ns = MOD_DIR / "data" / "fireproofboats"
    ids: list[str] = []
    for item_id, template, planks_id, base_boat_id, cat, col_name in BOAT_ITEMS:
        ids.append(item_id)
        ca.write_json(
            data_ns / "horizon" / "item" / f"{item_id}.json",
            {
                "template": template,
                "max_stack_size": 1,
                "components": {
                    "minecraft:damage_resistant": {"types": "#minecraft:is_fire"},
                },
            },
        )
        if planks_id is not None:
            recipe = {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "group": "boat",
                "pattern": ["# #", "###"],
                "key": {"#": planks_id},
                "result": {"id": f"fireproofboats:{item_id}", "count": 1},
            }
        else:
            recipe = {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "group": "chest_boat",
                "ingredients": ["minecraft:chest", base_boat_id],
                "result": {"id": f"fireproofboats:{item_id}", "count": 1},
            }
        ca.write_json(data_ns / "recipe" / f"{item_id}.json", recipe)
        ca.write_item_assets(MOD_DIR, "fireproofboats", item_id, category=cat, color=ca.COLOR_PALETTE[col_name])
    ca.write_lang(MOD_DIR, "fireproofboats", [], ids)
    print(f"[CLEAN_ROOM_ORIGINAL] clean-room items={len(BOAT_ITEMS)} recipes={len(BOAT_ITEMS)} (0 [[jar]] deps).")


if __name__ == "__main__":
    main()
