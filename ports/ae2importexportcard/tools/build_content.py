#!/usr/bin/env python3
"""Generate mod/assets and mod/data for AE2 Import Export Card from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license).
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/ae2importexportcard-1.21.1-1.9.1.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ['ae2importexportcard', 'ae2']
ASSET_POLICY = 'PERMISSIVE_EXTRACT'

MOD_ID = "ae2importexportcard"
ITEMS = [
    "import_card",
    "export_card",
    "block_picker_card",
]


def emit_horizon_items_and_tab() -> None:
    """Emit Horizon 26.4.1 data-driven item declarations, creative tab, and item model defs."""
    for item_id in ITEMS:
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "horizon" / "item" / f"{item_id}.json",
            {
                "template": "minecraft:paper",
                "max_stack_size": 1,
            },
        )
        cc.write_item_definition(MOD_DIR, MOD_ID, item_id)

    cc.write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / "ae2importexportcard_tab.json",
        {
            "title": "itemGroup.ae2importexportcard",
            "icon": f"{MOD_ID}:import_card",
            "items": [f"{MOD_ID}:{item_id}" for item_id in ITEMS],
        },
    )


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        emit_horizon_items_and_tab()
        licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        print(f"[PERMISSIVE] data={counts} assets={assets} items={len(ITEMS)} licenses={licenses}")
    else:
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}. Use cc.stage_use_jar() if external layer needed.")


if __name__ == "__main__":
    main()
