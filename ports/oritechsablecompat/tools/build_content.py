#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Oritech-Sable Compat from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT

Notes:
- Upstream jar `oritechsablecompat-0.2.0-RELEASE.jar` has zero `data/` files and zero
  `oritechsablecompat` assets. Its only asset file is the leftover NeoForge MDK template
  `assets/examplemod/lang/en_us.json`, which is intentionally NOT extracted to avoid
  declaring or colliding on the `examplemod` namespace.
- This script removes any stale `mod/assets/examplemod` directory, emits clean
  `assets/oritechsablecompat/lang/en_us.json` keys for the Horizon compat bridge, and
  copies any upstream license/notice files if present in the jar.
"""
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/oritechsablecompat-0.2.0-RELEASE.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["oritechsablecompat"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"

LANG_EN_US = {
    "oritechsablecompat.name": "Oritech-Sable Compat",
    "oritechsablecompat.status.header": "Oritech-Sable Compat bridge active",
    "oritechsablecompat.plot.added": "Registered sublevel plot %s",
    "oritechsablecompat.plot.removed": "Removed sublevel plot %s",
    "oritechsablecompat.plot.cleared": "Cleared all registered sublevel plots",
    "oritechsablecompat.plot.missing": "Unknown sublevel plot %s",
    "oritechsablecompat.plot.empty": "No sublevel plots registered",
}


def main() -> None:
    # Remove any stale MDK leftover namespace extracted by earlier scaffold runs.
    stale_examplemod = MOD_DIR / "assets" / "examplemod"
    if stale_examplemod.exists():
        shutil.rmtree(stale_examplemod)
    stale_examplemod_data = MOD_DIR / "data" / "examplemod"
    if stale_examplemod_data.exists():
        shutil.rmtree(stale_examplemod_data)

    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        # Ensure NOTICE is bundled inside mod/ so cargo-horizon-mod packs it into .hmod root.
        port_notice = PORT_DIR / "NOTICE"
        if port_notice.exists():
            shutil.copy2(port_notice, MOD_DIR / "NOTICE")
        cc.write_json(MOD_DIR / "assets" / "oritechsablecompat" / "lang" / "en_us.json", LANG_EN_US)
        print(f"[PERMISSIVE] data={counts} extracted_assets={assets} generated_lang=1 licenses={licenses}")
    else:
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}.")


if __name__ == "__main__":
    main()
