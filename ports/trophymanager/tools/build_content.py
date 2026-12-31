#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and wire external ARR jar layer for Jonn's Trophies.

Asset policy: ARR_USE_JAR
- NEVER copy textures, models, sounds, or lang files from the source jar into mod/assets/ or .hmod.
- Declares clean-room Horizon 26.4.1 block definition, tags, loot table, and recipe JSON.
- Wires the player's local jar passively via `cargo-horizon-mod horizon-mod use-jar --take assets/trophymanager`
  (client-only prefix; jar bytes remain outside mod/ and .hmod).
"""
import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/trophymanager-1.21.1-3.0.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"
HORIZON_HOME = PORT_DIR / ".work" / "horizon-home"
NAMESPACES = ["trophymanager"]
ASSET_POLICY = "CLEAN_ROOM_ORIGINAL"


def write_clean_room_data() -> int:
    """Emit clean-room Horizon 26.4.1 data definitions under trophymanager and minecraft tags."""
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    written = 0

    # Block declaration matching TrophyBlock (hardness/resistance from smooth_stone_slab,
    # non-occluding, exact {facing, waterlogged} state properties, real block sound id).
    cc.write_json(
        DATA_DIR / "trophymanager" / "horizon" / "block" / "trophy.json",
        {
            "template": "minecraft:glass",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:stone",
                "requires_tool": True,
                "occludes": False,
            },
            "state_properties": {
                "facing": {
                    "type": "enum",
                    "values": ["north", "south", "east", "west"],
                },
                "waterlogged": {
                    "type": "boolean",
                },
            },
            "default_state": {
                "facing": "north",
                "waterlogged": "false",
            },
        },
    )
    written += 1

    # Tags (never emit shared compat namespaces like curios!).
    cc.write_json(
        DATA_DIR / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": ["trophymanager:trophy"]},
    )
    written += 1

    cc.write_json(
        DATA_DIR / "trophymanager" / "tags" / "block" / "trophy_base.json",
        {"replace": False, "values": ["#minecraft:slabs"]},
    )
    written += 1

    cc.write_json(
        DATA_DIR / "trophymanager" / "tags" / "item" / "trophy_base.json",
        {"replace": False, "values": ["#minecraft:slabs"]},
    )
    written += 1

    # Block loot table: drops itself preserving custom_name and custom_data components (MC 26.4.1 schema).
    cc.write_json(
        DATA_DIR / "trophymanager" / "loot_table" / "blocks" / "trophy.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": "trophymanager:trophy",
                            "modifier": {
                                "type": "minecraft:copy_components",
                                "source": "block_entity",
                                "include": [
                                    "minecraft:custom_name",
                                    "minecraft:custom_data",
                                ],
                            },
                        }
                    ],
                }
            ],
        },
    )
    written += 1

    # Custom crafting recipe matching trophymanager:item_trophy serializer.
    # Uses direct vanilla items for side/spin to avoid unresolved #c: tags in standalone Horizon.
    cc.write_json(
        DATA_DIR / "trophymanager" / "recipe" / "item_trophy.json",
        {
            "type": "trophymanager:item_trophy",
            "category": "misc",
            "base": {"tag": "trophymanager:trophy_base"},
            "side": {"item": "minecraft:iron_nugget"},
            "spin": {"item": "minecraft:redstone"},
        },
    )
    written += 1

    return written


def write_clean_room_assets() -> None:
    """Write standalone clean-room vanilla fallback model defs and lang (0 [[jar]] deps)."""
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    cc.write_json(
        ASSETS_DIR / "trophymanager" / "items" / "trophy.json",
        {
            "model": {
                "type": "minecraft:model",
                "model": "minecraft:block/smooth_stone_slab",
            }
        },
    )
    cc.write_json(
        ASSETS_DIR / "trophymanager" / "blockstates" / "trophy.json",
        {
            "multipart": [
                {"apply": {"model": "minecraft:block/smooth_stone_slab"}},
            ]
        },
    )
    sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
    import cleanroom_art as ca
    ca.write_lang(MOD_DIR, "trophymanager", ["trophy"], [])


def main() -> None:
    assert ASSET_POLICY == "CLEAN_ROOM_ORIGINAL", f"unexpected asset policy: {ASSET_POLICY}"
    count = write_clean_room_data()
    write_clean_room_assets()
    print(f"[CLEAN_ROOM_ORIGINAL] wrote {count} clean-room data files, fallback model defs, and lang (0 [[jar]] deps).")


if __name__ == "__main__":
    main()
