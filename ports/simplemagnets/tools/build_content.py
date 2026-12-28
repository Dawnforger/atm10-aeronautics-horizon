#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations for Simple Magnets and wire its ARR jar.

Asset policy: ARR_USE_JAR
  - NEVER copies upstream textures, models, sounds, or lang files into mod/ or .hmod.
  - Emits only clean-room Horizon 26.4.1 registry declarations (`data/simplemagnets/horizon/...`)
    and 26.4.1 item model definition pointers (`assets/simplemagnets/items/*.json`).
  - Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]`).
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/simplemagnets-1.1.12c-neoforge-mc1.21.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"

# Passive layers taken from the player's local jar (never copied into mod/ or .hmod).
TAKE_PREFIXES = [
    "assets/simplemagnets",
    "assets/minecraft/atlases",
    "data/simplemagnets/recipe",
    "data/simplemagnets/loot_table",
    "data/simplemagnets/advancement",
    "data/minecraft/tags/block/mineable/pickaxe.json",
    "data/curios/tags/item/charm.json",
]

ALL_ITEMS = [
    "basicmagnet",
    "advancedmagnet",
    "basic_demagnetization_coil",
    "advanced_demagnetization_coil",
]

FACING_VALUES = ["down", "up", "north", "south", "west", "east"]


def write_clean_room_declarations() -> None:
    # Items (max stack size 1, matching MagnetItem)
    cc.write_json(
        MOD_DIR / "data" / "simplemagnets" / "horizon" / "item" / "basicmagnet.json",
        {
            "template": "minecraft:iron_ingot",
            "max_stack_size": 1,
        },
    )
    cc.write_json(
        MOD_DIR / "data" / "simplemagnets" / "horizon" / "item" / "advancedmagnet.json",
        {
            "template": "minecraft:gold_ingot",
            "max_stack_size": 1,
        },
    )

    # Blocks (matching DemagnetizationCoilBlock: metal, hardness 3.0, resistance 5.0, pickaxe)
    coil_def = {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 5.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "occludes": False,
        },
        "state_properties": {
            "facing": {
                "type": "enum",
                "values": FACING_VALUES,
                "default": "down",
            }
        },
    }
    cc.write_json(
        MOD_DIR / "data" / "simplemagnets" / "horizon" / "block" / "basic_demagnetization_coil.json",
        coil_def,
    )
    cc.write_json(
        MOD_DIR / "data" / "simplemagnets" / "horizon" / "block" / "advanced_demagnetization_coil.json",
        coil_def,
    )

    # Creative tab (matching SimpleMagnets.GROUP)
    cc.write_json(
        MOD_DIR / "data" / "simplemagnets" / "horizon" / "creative_tab" / "simplemagnets.json",
        {
            "title": "itemGroup.simplemagnets",
            "icon": "simplemagnets:basicmagnet",
            "items": [f"simplemagnets:{item_id}" for item_id in ALL_ITEMS],
        },
    )

    # Horizon 26.4.1 item model definitions (clean-room JSON pointers to jar's item models)
    for item_id in ALL_ITEMS:
        cc.write_item_definition(MOD_DIR, "simplemagnets", item_id)


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR", f"Unexpected policy: {ASSET_POLICY}"
    write_clean_room_declarations()
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    print(f"[ARR_USE_JAR] Generated clean-room Horizon declarations ({len(ALL_ITEMS)} items, 2 blocks, 1 tab) and wired [[jar]] from {JAR_PATH.name}.")


if __name__ == "__main__":
    main()
