#!/usr/bin/env python3
"""Generate mod/assets for Ars Polymorphia from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (GNU LGPL 3.0, Qther).
The upstream jar contains 6 GUI sprite PNGs and no data/ files.
"""
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ars_polymorphia-1.0.3.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["ars_polymorphia"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"


def main() -> None:
    assert ASSET_POLICY == "PERMISSIVE_EXTRACT"

    # Clean previously generated namespace assets so rebuilds are idempotent.
    for ns in NAMESPACES:
        target = MOD_DIR / "assets" / ns
        if target.exists():
            shutil.rmtree(target)

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    license_files = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # Also keep upstream logo if present in jar root for package metadata completeness.
    logo_extracted = False
    with zipfile.ZipFile(JAR_PATH) as z:
        if "ars_polymorphia.png" in z.namelist():
            logo_dest = MOD_DIR / "assets" / "ars_polymorphia" / "textures" / "gui" / "logo.png"
            logo_dest.parent.mkdir(parents=True, exist_ok=True)
            logo_dest.write_bytes(z.read("ars_polymorphia.png"))
            logo_extracted = True

    # Ensure mod/data stays empty (upstream has no data/ files and must not claim compat namespaces).
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        for child in list(data_dir.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    else:
        data_dir.mkdir(parents=True, exist_ok=True)

    # Bundle NOTICE inside mod/ so cargo-horizon-mod packs it into the .hmod (PERMISSIVE_EXTRACT).
    notice_src = PORT_DIR / "NOTICE"
    notice_bundled = False
    if notice_src.exists():
        shutil.copyfile(notice_src, MOD_DIR / "NOTICE")
        notice_bundled = True

    print(
        f"[PERMISSIVE] data={counts} assets={assets} "
        f"logo={logo_extracted} notice_bundled={notice_bundled} license_files={license_files}"
    )


if __name__ == "__main__":
    main()
