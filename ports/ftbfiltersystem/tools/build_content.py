#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations and original assets for FTB Filter System.

Asset policy: CLEAN_ROOM_ORIGINAL
- Zero [[jar]] dependencies; never reads or copies upstream jar contents.
- Emits clean-room Horizon item declaration, MC 26.4.1 recipe, item model/texture, and lang.
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACE = "ftbfiltersystem"
ASSET_POLICY = "CLEAN_ROOM_ORIGINAL"


def main():
    assert ASSET_POLICY == "CLEAN_ROOM_ORIGINAL"

    ca.write_json(
        MOD_DIR / "data" / NAMESPACE / "horizon" / "item" / "smart_filter.json",
        {"template": "minecraft:paper"},
    )
    ca.write_json(
        MOD_DIR / "data" / NAMESPACE / "recipe" / "smart_filter.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "P": "minecraft:paper",
                "S": "minecraft:string",
                "T": "minecraft:stick",
            },
            "pattern": ["TST", "SPS", "TST"],
            "result": {"count": 1, "id": "ftbfiltersystem:smart_filter"},
        },
    )
    ca.write_item_assets(
        MOD_DIR,
        NAMESPACE,
        "smart_filter",
        category="plate",
        color=ca.COLOR_PALETTE["light_blue"],
    )
    ca.write_lang(MOD_DIR, NAMESPACE, [], ["smart_filter"])
    ca.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "minecraft:single", "resource": f"{NAMESPACE}:item/smart_filter"}]},
    )
    print("[CLEAN_ROOM_ORIGINAL] Generated standalone item, recipe, texture, model, and lang (0 [[jar]] deps).")


if __name__ == "__main__":
    main()
