#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Sophisticated Item Actions from its ATM10A jar.

Asset policy: CLEAN_ROOM_ORIGINAL
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/sophisticateditemactions-1.21.1-0.5.18.441.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ['sophisticateditemactions']
ASSET_POLICY = 'CLEAN_ROOM_ORIGINAL'


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        print(f"[PERMISSIVE] data={counts} assets={assets}")
    else:
        # ARR: never copy assets/data into mod/. Wire jar via [[jar]] external layer if needed.
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}. Use cc.stage_use_jar() if external layer needed.")


if __name__ == "__main__":
    main()
