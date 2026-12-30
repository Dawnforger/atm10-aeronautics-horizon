#!/usr/bin/env python3
"""Generate clean-room Horizon metadata/data and MC 26.4.1 item pointer JSONs for AEInfinityBooster.

Asset policy: ARR_USE_JAR
Upstream textures, models, and all 11 locale files are layered at runtime via `[[jar]]`
in `mod/horizon-mod.toml` (verified by exact SHA-512). This script NEVER reads, extracts,
or copies any file from the upstream Java jar.

Only clean-room MC 26.4.1 `assets/aeinfinitybooster/items/*.json` pointer files are emitted
under `mod/assets/` so the authentic upstream jar textures, models, and translations are not
shadowed by placeholders.

The upstream `infinity_card` shaped recipe (`ERE`/`RSR`/`NNN`, requiring `ae2:wireless_booster`)
and its unlock advancement are emitted dynamically via `Hooks::data_pack_files` only when `ae2`
or `ae2:wireless_booster` is present; the self-contained `dimension_card` recipe + advancement
are emitted here.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "aeinfinitybooster"


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    data_ns = MOD_DIR / "data" / NS
    clean_dir(MOD_DIR / "assets")
    clean_dir(MOD_DIR / "data")

    # Clean-room MC 26.4.1 item definitions pointing to upstream [[jar]] models/textures.
    for item in ("infinity_card", "dimension_card"):
        cc.write_item_definition(MOD_DIR, NS, item)

    # Horizon creative mode tab (icon + items match upstream AEInfinityBooster.java).
    cc.write_json(
        data_ns / "horizon" / "creative_tab" / "aebooster.json",
        {
            "title": "AE Infinity Booster",
            "icon": f"{NS}:infinity_card",
            "items": [
                f"{NS}:infinity_card",
                f"{NS}:dimension_card",
            ],
        },
    )

    # Self-contained shaped crafting recipe for Dimension Card (MC 26.4.1 flattened keys).
    # Upstream `infinity_card` recipe requires `ae2:wireless_booster` and is contributed
    # conditionally at runtime in `Hooks::data_pack_files`.
    cc.write_json(
        data_ns / "recipe" / "dimension_card.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "E": "minecraft:ender_eye",
                "N": "minecraft:nether_star",
                "R": f"{NS}:infinity_card",
            },
            "pattern": ["RNR", "NEN", "RNR"],
            "result": {"count": 1, "id": f"{NS}:dimension_card"},
        },
    )

    # Recipe unlock advancement for Dimension Card.
    cc.write_json(
        data_ns / "advancement" / "recipes" / "misc" / "dimension_card.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_item": {
                    "conditions": {"items": [{"items": f"{NS}:infinity_card"}]},
                    "trigger": "minecraft:inventory_changed",
                },
                "has_the_recipe": {
                    "conditions": {"recipe": f"{NS}:dimension_card"},
                    "trigger": "minecraft:recipe_unlocked",
                },
            },
            "requirements": [["has_the_recipe", "has_item"]],
            "rewards": {"recipes": [f"{NS}:dimension_card"]},
        },
    )

    print(
        "[ARR_USE_JAR] generated 2 clean-room MC 26.4.1 items/*.json pointers, "
        "creative_tab/aebooster.json, recipe/dimension_card.json, "
        "advancement/recipes/misc/dimension_card.json "
        "(upstream textures/models/11 langs layered via [[jar]]; zero jar bytes copied)"
    )


if __name__ == "__main__":
    main()
