#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions for Trash Cans (`trashcans`).

Asset policy: ARR_USE_JAR
- Never copies upstream textures, models, sounds, or lang files into `mod/assets/` or `.hmod`.
- Generates clean-room Horizon 26.4.1 block definitions, loot tables, crafting recipes, and tags.
- Wires the player's local upstream jar via `cargo-horizon-mod use-jar` as a client-only
  `[[jar]]` passive layer (`assets/trashcans` + `assets/minecraft/atlases`).
- Generates minimal Horizon 26.4.1 item model definition pointers (`assets/trashcans/items/*.json`)
  referencing `trashcans:item/<id>` (which did not exist in MC 1.21.1 jars).
"""
from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/trashcans-1.1.2-neoforge-mc1.21.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"
TAKE_PREFIXES = ["assets/trashcans", "assets/minecraft/atlases"]

# Clean-room voxel geometry matching Trash Cans' 3-box silhouette (base, lid, upper lid).
TRASH_CAN_SHAPE = [
    [0.1875, 0.0, 0.1875, 0.8125, 0.75, 0.8125],
    [0.125, 0.75, 0.125, 0.875, 0.8125, 0.875],
    [0.1875, 0.78125, 0.1875, 0.8125, 0.84375, 0.8125],
]

BLOCKS = [
    "item_trash_can",
    "liquid_trash_can",
    "energy_trash_can",
    "ultimate_trash_can",
]


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_blocks() -> None:
    for block in BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / "trashcans" / "horizon" / "block" / f"{block}.json",
            {
                "template": "minecraft:heavy_core",
                "item": True,
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                    "occludes": False,
                },
                "shapes": {"default": TRASH_CAN_SHAPE},
                "collision_shapes": {"default": TRASH_CAN_SHAPE},
            },
        )


def write_loot_tables() -> None:
    for block in BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / "trashcans" / "loot_table" / "blocks" / f"{block}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"trashcans:{block}",
                            }
                        ],
                    }
                ],
                "random_sequence": f"trashcans:blocks/{block}",
            },
        )


def write_recipes() -> None:
    shaped = {
        "item_trash_can": "#c:chests/wooden",
        "liquid_trash_can": "#c:buckets/empty",
        "energy_trash_can": "#c:dusts/redstone",
    }
    for block, core_ingredient in shaped.items():
        cc.write_json(
            MOD_DIR / "data" / "trashcans" / "recipe" / f"{block}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": [
                    "AAA",
                    "BCB",
                    "BBB",
                ],
                "key": {
                    "A": "#c:stones",
                    "B": "#c:cobblestones",
                    "C": core_ingredient,
                },
                "result": {
                    "id": f"trashcans:{block}",
                },
            },
        )

    cc.write_json(
        MOD_DIR / "data" / "trashcans" / "recipe" / "ultimate_trash_can.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [
                "trashcans:item_trash_can",
                "trashcans:liquid_trash_can",
                "trashcans:energy_trash_can",
            ],
            "result": {
                "id": "trashcans:ultimate_trash_can",
            },
        },
    )


def write_tags() -> None:
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "replace": False,
            "values": [f"trashcans:{b}" for b in BLOCKS],
        },
    )
    common_item_tags = {
        "stones.json": [
            "minecraft:stone",
            "minecraft:andesite",
            "minecraft:diorite",
            "minecraft:granite",
            "minecraft:deepslate",
        ],
        "cobblestones.json": [
            "minecraft:cobblestone",
            "minecraft:cobbled_deepslate",
        ],
        "chests/wooden.json": [
            "minecraft:chest",
            "minecraft:trapped_chest",
        ],
        "buckets/empty.json": [
            "minecraft:bucket",
        ],
        "dusts/redstone.json": [
            "minecraft:redstone",
        ],
    }
    for rel, values in common_item_tags.items():
        cc.write_json(
            MOD_DIR / "data" / "c" / "tags" / "item" / rel,
            {"replace": False, "values": values},
        )


def write_creative_tab() -> None:
    cc.write_json(
        MOD_DIR / "data" / "trashcans" / "horizon" / "creative_tab" / "trashcans.json",
        {
            "title": "itemGroup.trashcans",
            "icon": "trashcans:ultimate_trash_can",
            "items": [f"trashcans:{b}" for b in BLOCKS],
        },
    )


def write_advancements() -> None:
    """Write clean-room MC 26.4.1 gameplay and recipe advancements."""
    cc.write_json(
        MOD_DIR / "data" / "trashcans" / "advancement" / "trash_can.json",
        {
            "display": {
                "icon": {"id": "trashcans:item_trash_can"},
                "title": {"translate": "trashcans.advancement.trash_can.title"},
                "description": {"translate": "trashcans.advancement.trash_can.description"},
                "frame": "task",
                "background": "minecraft:gui/advancements/backgrounds/stone",
                "show_toast": True,
                "announce_to_chat": True,
                "hidden": False,
            },
            "criteria": {
                "has_item_trash_can": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "trashcans:item_trash_can"}]},
                },
                "has_liquid_trash_can": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "trashcans:liquid_trash_can"}]},
                },
                "has_energy_trash_can": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "trashcans:energy_trash_can"}]},
                },
            },
            "requirements": [
                ["has_item_trash_can", "has_liquid_trash_can", "has_energy_trash_can"]
            ],
        },
    )
    cc.write_json(
        MOD_DIR / "data" / "trashcans" / "advancement" / "ultimate_trash_can.json",
        {
            "parent": "trashcans:trash_can",
            "display": {
                "icon": {"id": "trashcans:ultimate_trash_can"},
                "title": {"translate": "trashcans.advancement.ultimate_trash_can.title"},
                "description": {"translate": "trashcans.advancement.ultimate_trash_can.description"},
                "frame": "task",
                "show_toast": True,
                "announce_to_chat": True,
                "hidden": False,
            },
            "criteria": {
                "has_ultimate_trash_can": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "trashcans:ultimate_trash_can"}]},
                }
            },
            "requirements": [["has_ultimate_trash_can"]],
        },
    )
    recipe_triggers = {
        "item_trash_can": "#c:chests/wooden",
        "liquid_trash_can": "#c:buckets/empty",
        "energy_trash_can": "#c:dusts/redstone",
        "ultimate_trash_can": "trashcans:item_trash_can",
    }
    for block, trigger_item in recipe_triggers.items():
        cc.write_json(
            MOD_DIR / "data" / "trashcans" / "advancement" / "recipes" / "misc" / f"{block}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": {
                    "has_the_recipe": {
                        "trigger": "minecraft:recipe_unlocked",
                        "conditions": {"recipes": f"trashcans:{block}"},
                    },
                    "has_ingredient": {
                        "trigger": "minecraft:inventory_changed",
                        "conditions": {"items": [{"items": trigger_item}]},
                    },
                },
                "requirements": [["has_the_recipe", "has_ingredient"]],
                "rewards": {"recipes": [f"trashcans:{block}"]},
            },
        )


def write_lang() -> None:
    """Write clean-room en_us.json providing MC 26.4.1 block/tab/advancement keys."""
    cc.write_json(
        MOD_DIR / "assets" / "trashcans" / "lang" / "en_us.json",
        {
            "itemGroup.trashcans": "Trash Cans",
            "block.trashcans.item_trash_can": "Item Trash Can",
            "block.trashcans.liquid_trash_can": "Fluid Trash Can",
            "block.trashcans.energy_trash_can": "Energy Trash Can",
            "block.trashcans.ultimate_trash_can": "Ultimate Trash Can",
            "trashcans.block.item_trash_can": "Item Trash Can",
            "trashcans.block.liquid_trash_can": "Fluid Trash Can",
            "trashcans.block.energy_trash_can": "Energy Trash Can",
            "trashcans.block.ultimate_trash_can": "Ultimate Trash Can",
            "trashcans.advancement.trash_can.title": "Clean Disposal",
            "trashcans.advancement.trash_can.description": "Craft your first trash can",
            "trashcans.advancement.ultimate_trash_can.title": "All-in-One Void",
            "trashcans.advancement.ultimate_trash_can.description": "Craft an ultimate trash can",
        },
    )


def write_item_definition_pointers() -> None:
    """Write minimal MC 26.4.1 item model pointer JSONs (no upstream assets copied)."""
    for block in BLOCKS:
        cc.write_item_definition(MOD_DIR, "trashcans", block)


def wire_jar_layer() -> None:
    """Register the original jar as a client-only [[jar]] external asset layer."""
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar not found at {JAR_PATH}; skipping use-jar.")
        return
    env = os.environ.copy()
    env["PATH"] = f"{cc.PORTABLE_RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(cc.SHARED_CARGO_HOME)
    env["HORIZON_HOME"] = str(PORT_DIR / ".work" / "horizon-home")
    cmd = [str(cc.CARGO_HORIZON_MOD), "horizon-mod", "use-jar", str(JAR_PATH)]
    for pref in TAKE_PREFIXES:
        cmd.extend(["--take", pref])
    res = subprocess.run(cmd, cwd=str(MOD_DIR), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        raise RuntimeError(f"use-jar failed for {JAR_PATH.name}: {res.stderr or res.stdout}")
    print(f"[ARR] Wired client-only [[jar]] layer: {TAKE_PREFIXES}")


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR", f"Unexpected policy: {ASSET_POLICY}"
    # Regenerate clean-room data/ and minimal item pointers only (never copy ARR assets).
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")
    write_blocks()
    write_creative_tab()
    write_loot_tables()
    write_recipes()
    write_advancements()
    write_tags()
    write_lang()
    write_item_definition_pointers()
    wire_jar_layer()
    print(
        f"[ARR] Generated clean-room data for {len(BLOCKS)} blocks, 1 creative tab, "
        f"{len(BLOCKS)} loot tables, 4 recipes, 6 advancements, pickaxe + 5 c: item tags, "
        f"clean-room en_us.json, and {len(BLOCKS)} item model pointer JSONs."
    )


if __name__ == "__main__":
    main()
