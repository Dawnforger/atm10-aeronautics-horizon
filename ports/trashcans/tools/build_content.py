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
    write_loot_tables()
    write_recipes()
    write_tags()
    write_item_definition_pointers()
    wire_jar_layer()
    print(
        f"[ARR] Generated clean-room data for {len(BLOCKS)} blocks, "
        f"{len(BLOCKS)} loot tables, 4 recipes, pickaxe + 5 c: item tags, "
        f"and {len(BLOCKS)} item model pointer JSONs."
    )


if __name__ == "__main__":
    main()
