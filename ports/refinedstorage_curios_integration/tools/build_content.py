#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Refined Storage - Curios Integration from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT)

Normalizations for Horizon 26.4.1:
- Extracts `data/refinedstorage_curios_integration/` (curios slot + entity definitions).
  Does NOT extract `data/curios/` into `mod/data/` so `horizon-mod.toml` never claims the
  foreign `curios` namespace; instead `Hooks::data_pack_files` emits
  `tags/curios:item/refinedstorage_curios_integration` with all 6 entries marked
  `"required": false` at server load / `/reload`.
- Extracts `assets/refinedstorage_curios_integration/` (slot icon + en_us lang)
- Copies upstream LICENSE/NOTICE files if present in the jar.
"""
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/refinedstorage-curios-integration-1.0.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["refinedstorage_curios_integration"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        foreign_curios_dir = MOD_DIR / "data" / "curios"
        if foreign_curios_dir.exists():
            shutil.rmtree(foreign_curios_dir)
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        print(
            f"[PERMISSIVE] data={counts} foreign_curios_via_hook=true "
            f"assets={assets} licenses={licenses}"
        )
    else:
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}. Use cc.stage_use_jar() if external layer needed.")


if __name__ == "__main__":
    main()
