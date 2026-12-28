#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content declarations for Applied Mekanistics (`appmek`).

Asset policy: ARR_USE_JAR
- Upstream textures, models, sounds, and lang files are NOT copied into `mod/assets/` or `.hmod`.
- Client-side upstream assets are wired via `[[jar]]` in `mod/horizon-mod.toml` (`use-jar`,
  taking only `assets/appmek` and `assets/ae2/screens/terminals/portable_chemical_cell.json`).
- All files generated here are clean-room Horizon 26.4.1 JSON declarations (item prototypes,
  creative tab, 26.4.1 item model-definition bridges, optional item tag, and gated crafting
  recipes in 26.4.1 flat-ingredient format).
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/Applied-Mekanistics-1.6.3.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

TIERS = ["1k", "4k", "16k", "64k", "256k"]

ITEM_SPECS: list[tuple[str, str, int]] = [
    ("chemical_cell_housing", "minecraft:iron_ingot", 64),
    *[
        (f"chemical_storage_cell_{tier}", "minecraft:paper", 1)
        for tier in TIERS
    ],
    *[
        (f"portable_chemical_cell_{tier}", "minecraft:paper", 1)
        for tier in TIERS
    ],
    ("chemical_p2p_tunnel", "minecraft:paper", 64),
]

P2P_ATTUNEMENT_TANKS = [
    "mekanism:basic_chemical_tank",
    "mekanism:advanced_chemical_tank",
    "mekanism:elite_chemical_tank",
    "mekanism:ultimate_chemical_tank",
    "mekanism:creative_chemical_tank",
]


def clean_generated() -> None:
    for sub in ("data", "assets"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)


def write_items_and_bridges() -> int:
    count = 0
    for item_id, template, max_stack in ITEM_SPECS:
        decl: dict[str, object] = {"template": template}
        if max_stack != 64:
            decl["max_stack_size"] = max_stack
        cc.write_json(MOD_DIR / "data" / "appmek" / "horizon" / "item" / f"{item_id}.json", decl)
        # Clean-room Horizon 26.4.1 item model definition bridging to the player's local [[jar]] model.
        # Does NOT copy any upstream textures, models, sounds, or lang files.
        cc.write_item_definition(MOD_DIR, "appmek", item_id, f"appmek:item/{item_id}")
        count += 1
    return count


def write_creative_tab() -> None:
    cc.write_json(
        MOD_DIR / "data" / "appmek" / "horizon" / "creative_tab" / "appmek.json",
        {
            "title": "text.appmek.creative_tab",
            "icon": "appmek:chemical_storage_cell_1k",
            "items": [f"appmek:{item_id}" for item_id, _, _ in ITEM_SPECS],
        },
    )


def write_tags() -> None:
    cc.write_json(
        MOD_DIR / "data" / "appmek" / "tags" / "item" / "p2p_attunements" / "chemical_p2p_tunnel.json",
        {
            "values": [
                {"id": tank, "required": False}
                for tank in P2P_ATTUNEMENT_TANKS
            ]
        },
    )


def write_recipes() -> int:
    recipe_dir = MOD_DIR / "data" / "appmek" / "recipe"
    ae2_and_mek = [
        {"type": "neoforge:mod_loaded", "modid": "ae2"},
        {"type": "neoforge:mod_loaded", "modid": "mekanism"},
    ]
    ae2_only = [
        {"type": "neoforge:mod_loaded", "modid": "ae2"},
    ]
    written = 0

    cc.write_json(
        recipe_dir / "chemical_cell_housing.json",
        {
            "neoforge:conditions": ae2_and_mek,
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "O": "#c:ingots/osmium",
                "Q": "ae2:quartz_glass",
                "R": "#c:dusts/redstone",
            },
            "pattern": [
                "QRQ",
                "R R",
                "OOO",
            ],
            "result": {
                "count": 1,
                "id": "appmek:chemical_cell_housing",
            },
        },
    )
    written += 1

    for tier in TIERS:
        cc.write_json(
            recipe_dir / f"chemical_storage_cell_{tier}.json",
            {
                "neoforge:conditions": ae2_only,
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [
                    "appmek:chemical_cell_housing",
                    f"ae2:cell_component_{tier}",
                ],
                "result": {
                    "count": 1,
                    "id": f"appmek:chemical_storage_cell_{tier}",
                },
            },
        )
        written += 1

        cc.write_json(
            recipe_dir / f"portable_chemical_cell_{tier}.json",
            {
                "neoforge:conditions": ae2_only,
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [
                    "ae2:chest",
                    f"ae2:cell_component_{tier}",
                    "ae2:energy_cell",
                    "appmek:chemical_cell_housing",
                ],
                "result": {
                    "count": 1,
                    "id": f"appmek:portable_chemical_cell_{tier}",
                },
            },
        )
        written += 1

    return written


def main() -> None:
    clean_generated()
    items = write_items_and_bridges()
    write_creative_tab()
    write_tags()
    recipes = write_recipes()
    # Keep ARR policy strict: verify jar exists only for reporting; [[jar]] is already wired
    # in mod/horizon-mod.toml via `cargo-horizon-mod horizon-mod use-jar`.
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    jar_wired = "[[jar]]" in manifest
    print(
        f"[ARR_USE_JAR] items={items} creative_tabs=1 tags=1 recipes={recipes} "
        f"jar_wired={jar_wired} source={JAR_PATH.name}"
    )


if __name__ == "__main__":
    main()
