#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Forbidden Arcanus from its ATM10A jar.

Asset policy: ARR_USE_JAR
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/forbidden_arcanus-1.21.1-2.6.2.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ['forbidden_arcanus']
ASSET_POLICY = 'ARR_USE_JAR'


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        print(f"[PERMISSIVE] data={counts} assets={assets}")
    else:
        # ARR: never copy assets/data into mod/. Wire the player's local jar via [[jar]] external layer.
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/forbidden_arcanus"])
        print(f"[ARR] Staged external jar layer for {JAR_PATH.name} (take=['assets/forbidden_arcanus']). No upstream files copied into mod/.")


if __name__ == "__main__":
    main()
