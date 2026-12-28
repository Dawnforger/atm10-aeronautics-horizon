#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Strut Your Stuff from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT)
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/struts-1.3.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["struts"]


def main():
    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # Make external Create wrench entry optional so the tag loads cleanly without Create.
    wrenches_tag = MOD_DIR / "data" / "struts" / "tags" / "item" / "wrenches.json"
    if wrenches_tag.exists():
        data = json.loads(wrenches_tag.read_text(encoding="utf-8"))
        new_values = []
        for entry in data.get("values", []):
            if isinstance(entry, str) and ":" in entry and not entry.startswith(("minecraft:", "struts:")):
                new_values.append({"id": entry, "required": False})
            else:
                new_values.append(entry)
        data["values"] = new_values
        cc.write_json(wrenches_tag, data)

    # Declare struts:girder_strut_structure matching StrutBlocks.java:
    # strength(3.0, 6.0), SoundType.NETHERITE_BLOCK, noOcclusion, noCollission, noLootTable,
    # WATERLOGGED property, no BlockItem, invisible render shape.
    cc.write_json(
        MOD_DIR / "data" / "struts" / "horizon" / "block" / "girder_strut_structure.json",
        {
            "template": "minecraft:glass",
            "item": False,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:netherite_block",
                "requires_tool": False,
                "occludes": False,
            },
            "shapes": {"default": []},
            "collision_shapes": {"default": []},
            "state_properties": {
                "waterlogged": {
                    "type": "boolean",
                }
            },
            "default_state": {"waterlogged": "false"},
        },
    )

    # Clean-room invisible blockstate & model matching RenderShape.INVISIBLE.
    cc.write_json(
        MOD_DIR / "assets" / "struts" / "blockstates" / "girder_strut_structure.json",
        {
            "variants": {
                "": {"model": "struts:block/girder_strut_structure"},
            }
        },
    )
    cc.write_json(
        MOD_DIR / "assets" / "struts" / "models" / "block" / "girder_strut_structure.json",
        {
            "textures": {
                "particle": "minecraft:block/iron_block",
            }
        },
    )

    print(f"[PERMISSIVE] data={counts} assets={assets} + girder_strut_structure decl")


if __name__ == "__main__":
    main()
