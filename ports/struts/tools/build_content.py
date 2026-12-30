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

    # Preserve upstream attribution inside the mod dir (and check .hmod packing).
    notice_src = PORT_DIR / "NOTICE"
    stale_asset_notice = MOD_DIR / "assets" / "struts" / "NOTICE"
    if stale_asset_notice.exists():
        stale_asset_notice.unlink()
    if notice_src.exists():
        (MOD_DIR / "NOTICE").write_text(notice_src.read_text(encoding="utf-8"), encoding="utf-8")

    # Add display name for struts:girder_strut_structure while preserving extracted upstream lang keys.
    lang_path = MOD_DIR / "assets" / "struts" / "lang" / "en_us.json"
    if lang_path.exists():
        lang_data = json.loads(lang_path.read_text(encoding="utf-8"))
        lang_data.setdefault("block.struts.girder_strut_structure", "Girder Strut Structure")
        cc.write_json(lang_path, lang_data)

    # Declare struts:girder_strut_structure matching StrutBlocks.java:
    # strength(3.0, 6.0), SoundType.NETHERITE_BLOCK, noOcclusion, noCollission, noLootTable,
    # replaceable(), mapColor(MapColor.METAL = 6), pushReaction(PushReaction.DESTROY via BlockPart),
    # WATERLOGGED property, no BlockItem, invisible render shape (empty block model).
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
                "replaceable": True,
                "map_color": 6,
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
