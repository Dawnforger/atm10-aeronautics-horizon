#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Wits from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT
"""
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/wits-neoforge-1.3.1.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ['wits']
ASSET_POLICY = 'PERMISSIVE_EXTRACT'


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        with zipfile.ZipFile(JAR_PATH) as zf:
            if "LICENSE_wits.txt" in zf.namelist():
                (PORT_DIR / "LICENSE_wits.txt").write_bytes(zf.read("LICENSE_wits.txt"))
        print(f"[PERMISSIVE] data={counts} assets={assets}")
    else:
        # ARR: never copy assets/data into mod/. Wire jar via [[jar]] external layer if needed.
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}. Use cc.stage_use_jar() if external layer needed.")


if __name__ == "__main__":
    main()
